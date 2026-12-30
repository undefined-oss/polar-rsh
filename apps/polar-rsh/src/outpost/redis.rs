//! The store plumbing: the fail-fast connection, the commands, the cached
//! scripts, the fleet's locks and backoff.

use std::{
    sync::{Arc, atomic::Ordering},
    time::{Duration, Instant},
};

use redis::{Value as RedisValue, aio::MultiplexedConnection};
use tokio::time::sleep;

use super::{
    RequestBody, TELEMETRY_CAP, TIMEOUT,
    errors::{OutpostError, is_lost},
    scripts::{
        APPLY_GRANTS, APPLY_SNAPSHOT, BACKOFF, COMMIT_PULL, CONFIRM, EXTEND_LOCK, LuaScript,
        PREPARE_SNAPSHOT, PUSH_TELEMETRY, READ_GRANTS, READ_STATES, RELEASE_LOCK, WRITE_BUCKET,
    },
    shared::{Shared, array, now_ms, opt_i64, opt_string},
};

impl<S, B> Shared<S>
where
    S: tower::Service<http::Request<RequestBody>, Response = http::Response<B>>
        + Clone
        + Send
        + Sync
        + 'static,
    S::Future: Send,
    S::Error: std::error::Error + Send + Sync + 'static,
    B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    pub(super) async fn connect_redis(&self) -> Result<MultiplexedConnection, OutpostError> {
        let deadline = Instant::now() + Duration::from_secs(TIMEOUT);
        let mut failures = 0u32;
        loop {
            // A connection the server closes at once, as under a burst of
            // new ones, is tried again until the timeout.
            let failure = match self.store.redis.get_multiplexed_async_connection().await {
                Ok(connection) => {
                    let mut connection = connection;
                    match redis::cmd("PING").query_async::<RedisValue>(&mut connection).await {
                        Ok(_) => return Ok(connection),
                        Err(error) => error,
                    }
                }
                Err(error) => error,
            };
            if Instant::now() >= deadline {
                return Err(OutpostError::from(failure));
            }
            failures += 1;
            let delay = (0.1_f64 * 2_f64.powi(failures.min(16) as i32 - 1)).min(2.0);
            sleep(Duration::from_secs_f64(delay)).await;
        }
    }

    pub(super) async fn connection(&self) -> Result<MultiplexedConnection, OutpostError> {
        self.store.conn.read().await.clone().ok_or(OutpostError::NotRunning)
    }

    /// What the merchant calls fails while the instance is stopped. The
    /// pull goes on behind it, at its backoff: one that succeeds ends the
    /// failure.
    pub(super) async fn require_running(self: &Arc<Self>) -> Result<(), OutpostError> {
        if let Some(failure) = self.fleet.load().failure.clone() {
            self.refresh_quietly();
            return Err(failure);
        }
        self.require_redis().await
    }

    pub(super) async fn require_redis(&self) -> Result<(), OutpostError> {
        if !self.lifecycle.running.load(Ordering::SeqCst) {
            return Err(OutpostError::NotRunning);
        }
        // Fail fast during an outage: the reconnect says when Redis answers
        // again.
        if !self.store.available.load(Ordering::SeqCst) {
            return Err(OutpostError::RedisLost);
        }
        Ok(())
    }

    fn refresh_quietly(self: &Arc<Self>) {
        let shared = self.clone();
        self.spawn_task(async move {
            if let Err(error) = shared.refresh().await {
                // A Redis that does not answer does not stop the loop; any
                // other failure here stopped upstream's task group.
                if !matches!(error, OutpostError::Redis(_) | OutpostError::RedisLost) {
                    eprintln!("outpost: background refresh failed: {error}");
                }
            }
        });
    }

    /// Reads and writes fail fast until Redis answers again; a reconnect
    /// brings the connection back.
    fn lose_redis(self: &Arc<Self>) {
        if !self.store.available.load(Ordering::SeqCst)
            || !self.lifecycle.running.load(Ordering::SeqCst)
        {
            return;
        }
        self.store.available.store(false, Ordering::SeqCst);
        let shared = self.clone();
        self.spawn_task(async move {
            super::pull::reconnect(shared).await;
        });
    }

    /// Runs a Redis command's result, ending the link on a lost connection.
    pub(super) async fn check_redis<T>(
        self: &Arc<Self>,
        result: Result<T, redis::RedisError>,
    ) -> Result<T, OutpostError> {
        match result {
            Ok(value) => Ok(value),
            Err(error) if is_lost(&error) => {
                self.lose_redis();
                Err(OutpostError::RedisLost)
            }
            Err(error) => Err(OutpostError::Redis(error.to_string())),
        }
    }

    pub(super) async fn get(self: &Arc<Self>, key: &str) -> Result<Option<String>, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("GET").arg(key).query_async::<RedisValue>(&mut connection).await;
        Ok(opt_string(&self.check_redis(result).await?))
    }

    pub(super) async fn set(self: &Arc<Self>, key: &str, value: &str) -> Result<(), OutpostError> {
        let mut connection = self.connection().await?;
        let result =
            redis::cmd("SET").arg(key).arg(value).query_async::<RedisValue>(&mut connection).await;
        self.check_redis(result).await.map(|_| ())
    }

    pub(super) async fn exists(self: &Arc<Self>, key: &str) -> Result<i64, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("EXISTS").arg(key).query_async::<i64>(&mut connection).await;
        self.check_redis(result).await
    }

    pub(super) async fn delete(self: &Arc<Self>, key: &str) -> Result<i64, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("DEL").arg(key).query_async::<i64>(&mut connection).await;
        self.check_redis(result).await
    }

    pub(super) async fn hget(
        self: &Arc<Self>,
        key: &str,
        field: &str,
    ) -> Result<Option<String>, OutpostError> {
        let mut connection = self.connection().await?;
        let result =
            redis::cmd("HGET").arg(key).arg(field).query_async::<RedisValue>(&mut connection).await;
        Ok(opt_string(&self.check_redis(result).await?))
    }

    pub(super) async fn hkeys(self: &Arc<Self>, key: &str) -> Result<Vec<String>, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("HKEYS").arg(key).query_async::<RedisValue>(&mut connection).await;
        Ok(array(self.check_redis(result).await?).iter().filter_map(opt_string).collect())
    }

    pub(super) async fn hmget(
        self: &Arc<Self>,
        key: &str,
        fields: &[&str],
    ) -> Result<Vec<Option<String>>, OutpostError> {
        let mut connection = self.connection().await?;
        let mut command = redis::cmd("HMGET");
        command.arg(key);
        for field in fields {
            command.arg(field);
        }
        let result = command.query_async::<RedisValue>(&mut connection).await;
        Ok(array(self.check_redis(result).await?).iter().map(opt_string).collect())
    }

    pub(super) async fn hincrby(
        self: &Arc<Self>,
        key: &str,
        field: &str,
        delta: i64,
    ) -> Result<i64, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("HINCRBY")
            .arg(key)
            .arg(field)
            .arg(delta)
            .query_async::<i64>(&mut connection)
            .await;
        self.check_redis(result).await
    }

    pub(super) async fn card(self: &Arc<Self>, key: &str) -> Result<i64, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("SCARD").arg(key).query_async::<i64>(&mut connection).await;
        self.check_redis(result).await
    }

    /// Calls a cached Redis script, running it whole once the server does
    /// not hold it cached.
    pub(super) async fn call_script(
        self: &Arc<Self>,
        script: &LuaScript,
        keys: &[String],
        args: &[String],
    ) -> Result<RedisValue, OutpostError> {
        let result = self.eval_script(script, keys, args, false).await;
        if let Err(OutpostError::Redis(message)) = &result
            && message.contains("NOSCRIPT")
        {
            return self.eval_script(script, keys, args, true).await;
        }
        result
    }

    /// Calls a cached Redis script with binary arguments — the telemetry
    /// exports are protobuf bytes, not strings. Same NOSCRIPT retry.
    pub(super) async fn call_script_bytes(
        self: &Arc<Self>,
        script: &LuaScript,
        keys: &[String],
        args: &[Vec<u8>],
    ) -> Result<RedisValue, OutpostError> {
        let result = self.eval_script_bytes(script, keys, args, false).await;
        if let Err(OutpostError::Redis(message)) = &result
            && message.contains("NOSCRIPT")
        {
            return self.eval_script_bytes(script, keys, args, true).await;
        }
        result
    }

    async fn eval_script(
        self: &Arc<Self>,
        script: &LuaScript,
        keys: &[String],
        args: &[String],
        whole: bool,
    ) -> Result<RedisValue, OutpostError> {
        let args: Vec<Vec<u8>> = args.iter().map(|arg| arg.as_bytes().to_vec()).collect();
        self.eval_script_bytes(script, keys, &args, whole).await
    }

    async fn eval_script_bytes(
        self: &Arc<Self>,
        script: &LuaScript,
        keys: &[String],
        args: &[Vec<u8>],
        whole: bool,
    ) -> Result<RedisValue, OutpostError> {
        let mut connection = self.connection().await?;
        let mut command = redis::cmd(if whole { "EVAL" } else { "EVALSHA" });
        command.arg(if whole { script.code() } else { script.sha() });
        command.arg(keys.len());
        for key in keys {
            command.arg(key);
        }
        for argument in args {
            command.arg(argument);
        }
        let result = command.query_async::<RedisValue>(&mut connection).await;
        self.check_redis(result).await
    }

    /// The scripts wait cached on the server: every later call is one
    /// EVALSHA.
    pub(super) async fn prewarm_scripts(self: &Arc<Self>) -> Result<(), OutpostError> {
        for script in [
            &READ_STATES,
            &PREPARE_SNAPSHOT,
            &WRITE_BUCKET,
            &CONFIRM,
            &APPLY_SNAPSHOT,
            &COMMIT_PULL,
            &APPLY_GRANTS,
            &READ_GRANTS,
            &EXTEND_LOCK,
            &RELEASE_LOCK,
            &BACKOFF,
        ] {
            let mut connection = self.connection().await?;
            let result = redis::cmd("SCRIPT")
                .arg("LOAD")
                .arg(script.code())
                .query_async::<RedisValue>(&mut connection)
                .await;
            self.check_redis(result).await.map(|_| ())?;
        }
        Ok(())
    }

    /// A lock holds its owner's token: only the owner extends or releases
    /// it. Past its TTL, it may be another instance's. The TTL is in
    /// seconds.
    pub(super) async fn take_lock(
        self: &Arc<Self>,
        key: &str,
        ttl: u64,
    ) -> Result<Option<String>, OutpostError> {
        let token = uuid::Uuid::new_v4().simple().to_string();
        let mut connection = self.connection().await?;
        let result = redis::cmd("SET")
            .arg(key)
            .arg(&token)
            .arg("PX")
            .arg(ttl * 1000)
            .arg("NX")
            .query_async::<RedisValue>(&mut connection)
            .await;
        let taken = self.check_redis(result).await?;
        Ok(if matches!(taken, RedisValue::Nil) { None } else { Some(token) })
    }

    pub(super) async fn extend_lock(
        self: &Arc<Self>,
        key: &str,
        token: &str,
        ttl: u64,
    ) -> Result<bool, OutpostError> {
        let args = vec![token.to_owned(), (ttl * 1000).to_string()];
        let result = self.call_script(&EXTEND_LOCK, &[key.to_owned()], &args).await?;
        Ok(opt_i64(&result).unwrap_or(0) != 0)
    }

    pub(super) async fn release_lock(
        self: &Arc<Self>,
        key: &str,
        token: &str,
    ) -> Result<bool, OutpostError> {
        let result =
            self.call_script(&RELEASE_LOCK, &[key.to_owned()], &[token.to_owned()]).await?;
        Ok(opt_i64(&result).unwrap_or(0) != 0)
    }

    /// One more failure on the key, for the whole fleet: when to try again,
    /// in milliseconds since the epoch, as the backoff script stores it. A
    /// Redis that does not answer counts the failure locally.
    pub(super) async fn back_off(
        self: &Arc<Self>,
        key: &str,
        forget_after: Option<i64>,
        first: u64,
        maximum: u64,
    ) -> i64 {
        let local = now_ms() + (first * 1000) as i64;
        if !self.lifecycle.running.load(Ordering::SeqCst) {
            return local;
        }
        let mut args =
            vec![now_ms().to_string(), (first * 1000).to_string(), (maximum * 1000).to_string()];
        if let Some(forget) = forget_after {
            args.push(forget.to_string());
        }
        match self.call_script(&BACKOFF, &[key.to_owned()], &args).await {
            Ok(retry_at) => opt_i64(&retry_at).unwrap_or(local),
            Err(_) => local,
        }
    }

    /// One HTTP request to Polar, through the endpoint's transport.
    pub(super) async fn request<T: serde::de::DeserializeOwned>(
        &self,
        method: http::Method,
        path: &str,
        body: Option<Vec<u8>>,
        timeout: Option<Duration>,
    ) -> Result<T, OutpostError> {
        self.polar.endpoint.request(method, path, body, timeout).await
    }

    /// The shared Redis key the fleet's telemetry of one kind lives under:
    /// a capped list, the newest exports kept.
    pub(super) fn telemetry_key(&self, kind: &str) -> String {
        format!("{}:telemetry:{kind}", self.prefix())
    }

    /// Hands this instance's serialized exports to the shared Redis, both
    /// kinds in one command. A Redis that does not answer keeps them
    /// waiting, the newest at most, for the next flush.
    pub(super) async fn push_telemetry(self: &Arc<Self>) {
        if !self.telemetry.is_enabled() {
            return;
        }
        let Some(buffer) = self.telemetry.take_buffer() else { return };
        let (spans, metrics) = buffer.take();
        if spans.is_empty() && metrics.is_empty() {
            return;
        }
        // The script counts the spans, then the values follow: spans
        // first, metrics after.
        let mut args: Vec<Vec<u8>> = Vec::with_capacity(2 + spans.len() + metrics.len());
        args.push(TELEMETRY_CAP.to_string().into_bytes());
        args.push(spans.len().to_string().into_bytes());
        args.extend(spans.iter().cloned());
        args.extend(metrics.iter().cloned());
        let keys = vec![self.telemetry_key("spans"), self.telemetry_key("metrics")];
        if self.call_script_bytes(&PUSH_TELEMETRY, &keys, &args).await.is_err() {
            // A fleet that stops pulling keeps its newest exports only.
            buffer.put_back(spans, metrics, TELEMETRY_CAP);
        }
    }
}
