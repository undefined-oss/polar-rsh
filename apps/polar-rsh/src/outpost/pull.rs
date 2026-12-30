//! The pull: one instance of the fleet pages Polar's changes at a time,
//! everyone learns the result through Redis, and a timer keeps it on
//! schedule.

use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use http::Method;
use redis::Value as RedisValue;
use tokio::{
    sync::{Semaphore, watch},
    task::JoinSet,
    time::{Instant, sleep},
};

use super::{
    MAX_PULL_RETRY_DELAY, POLL_INTERVAL, PULL_CHECK_INTERVAL, PULL_CONCURRENCY, PULL_INTERVAL,
    PULL_LIMIT, PULL_LOCK_TTL, PULL_RETRY_DELAY, RELAY_LOCK_TTL, REPORT_INTERVAL, RequestBody,
    TIMEOUT,
    errors::OutpostError,
    scripts::COMMIT_PULL,
    shared::{
        FetchEvent, LockRenewer, Shared, ThrottledRenewer, array, is_client_error, millis, now_ms,
        opt_i64, opt_string, percent_encode_query,
    },
    telemetry::SpanGuard,
    wire::{Changes, Snapshot},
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
    /// Starts the pull once due and no other instance pulled since. Waits
    /// for it, at most `snapshot_timeout`, once Redis may be stale, unless
    /// the last pull failed.
    pub(super) async fn refresh(self: &Arc<Self>) -> Result<(), OutpostError> {
        if !self.pull_due() {
            return Ok(());
        }
        self.load_pull().await?;
        if !self.pull_due() {
            return Ok(());
        }
        let stale = {
            let fleet = self.fleet.load_full();
            now_ms() - fleet.pulled_at >= 2 * fleet.pull_interval && fleet.pull_retry_at == 0
        };
        let pulling = self.start_pull(stale).await;
        if stale {
            let timeout = self.snapshot_timeout;
            let _ = tokio::time::timeout(timeout, pulling.wait()).await;
        }
        Ok(())
    }

    fn pull_due(&self) -> bool {
        let now = now_ms();
        let fleet = self.fleet.load_full();
        now - fleet.pulled_at >= fleet.pull_interval && now >= fleet.pull_retry_at
    }

    pub(super) async fn load_pull(self: &Arc<Self>) -> Result<(), OutpostError> {
        let fields = ["pulled_at", "next_poll_in", "retry_at", "configuration", "reset"];
        let values = self.hmget(&self.pull_key(), &fields).await?;
        let configured = values[3].as_deref().and_then(|text| text.parse::<i64>().ok());
        let revision = self.configuration_revision();
        // Another instance pulled a new configuration, maybe while this one
        // started. Redis holds it; once Redis lost it, the next read tries
        // again.
        if configured != revision && self.configure(super::client::ConfigureSource::Redis).await? {
            self.fleet.rcu(|fleet| {
                let mut next = (**fleet).clone();
                next.configuration_revision = configured;
                Arc::new(next)
            });
        }
        let pulled_at = values[0].as_deref().and_then(millis).unwrap_or(0);
        let next_poll_in = values[1].as_deref().and_then(millis).unwrap_or(PULL_INTERVAL * 1000);
        let retry_at = values[2].as_deref().and_then(millis).unwrap_or(0);
        let resets = values[4].as_deref().and_then(|text| text.parse::<i64>().ok());
        // One reply from the pull hash, one move of the fleet's cells.
        self.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.pulled(pulled_at);
            next.pull_interval = next_poll_in;
            next.pull_retry_at = retry_at;
            next.resets = resets;
            Arc::new(next)
        });
        Ok(())
    }

    /// `wait`: a read needs the pull's snapshots, and waits for another
    /// instance's pull to end.
    async fn start_pull(self: &Arc<Self>, wait: bool) -> Arc<FetchEvent> {
        let mut pulling = self.pipeline.pulling.lock().await;
        if let Some(pulling) = pulling.as_ref() {
            return pulling.clone();
        }
        let done = Arc::new(FetchEvent::new());
        *pulling = Some(done.clone());
        drop(pulling);
        let shared = self.clone();
        let running = done.clone();
        self.spawn_task(async move {
            shared.run_pull(running, wait).await;
        });
        done
    }

    async fn run_pull(self: Arc<Self>, done: Arc<FetchEvent>, wait: bool) {
        // The pull rides one span: the pages it walks and the lock it holds
        // land on it, and the mark it leaves tells a later read how many
        // pulls its numbers stand for.
        let mut span = self.telemetry.span("outpost.pull", &[]);
        let result = self.pull_changes(&mut span, wait).await;
        let error = match &result {
            Err(error) => {
                span.error(error);
                Some(error.clone())
            }
            Ok(()) => None,
        };
        drop(span);
        // A pull that succeeded relays the fleet's telemetry in the
        // background: no failure of it stops Outpost.
        if error.is_none() && self.telemetry.is_enabled() {
            let shared = self.clone();
            self.spawn_task(async move {
                // Telemetry is best effort: no failure of it stops Outpost.
                let _ = shared.report_redis_size().await;
                let _ = shared.relay_telemetry().await;
            });
        }
        if let Some(error) = error {
            // Polar or Redis failed: the next pull starts again from the
            // same cursor, later.
            let retry_at =
                self.back_off(&self.pull_key(), None, PULL_RETRY_DELAY, MAX_PULL_RETRY_DELAY).await;
            self.fleet.rcu(|fleet| {
                let mut next = (**fleet).clone();
                next.pull_retry_at = retry_at;
                Arc::new(next)
            });
            self.fail_unless_transient(error);
        }
        self.pipeline.pulling.lock().await.take();
        done.trigger();
    }

    /// One instance of the fleet pulls at a time: the others learn the
    /// result through Redis.
    async fn pull_changes(
        self: &Arc<Self>,
        span: &mut SpanGuard,
        wait: bool,
    ) -> Result<(), OutpostError> {
        self.require_redis().await?;
        // A pull another instance failed still holds the fleet back.
        let retry_at = self.hget(&self.pull_key(), "retry_at").await?;
        if let Some(retry_at) = retry_at.as_deref().and_then(millis)
            && retry_at > now_ms()
        {
            self.fleet.rcu(|fleet| {
                let mut next = (**fleet).clone();
                next.pull_retry_at = retry_at;
                Arc::new(next)
            });
            return Ok(());
        }
        let Some(token) = self.take_lock(&self.pull_lock_key(), PULL_LOCK_TTL).await? else {
            // The pull leaves its span: another instance of the fleet holds
            // the lock, and this one's read learns nothing new.
            span.set_bool("outpost.pull.locked", true);
            // Unless a read needs it, this instance does not wait for the
            // other one's pull: it checks the pull again once a pull check
            // has passed.
            if wait {
                self.wait_for_pull().await?;
            } else {
                // Checks the pull again once a pull check has passed.
                self.fleet.rcu(|fleet| {
                    let mut next = (**fleet).clone();
                    next.pulled(now_ms() - next.pull_interval + PULL_CHECK_INTERVAL as i64 * 1000);
                    Arc::new(next)
                });
            }
            return Ok(());
        };
        let renewer = Arc::new(LockRenewer {
            shared: self.clone(),
            key: self.pull_lock_key(),
            token: token.clone(),
            ttl: PULL_LOCK_TTL,
        });
        let renewed = Arc::new(ThrottledRenewer::new(renewer.clone(), PULL_LOCK_TTL));
        let mut released = false;
        let pulled: Result<(), OutpostError> = async {
            loop {
                // Close lets the page loop out at its boundary; the
                // lock's release below still runs.
                if self.shutting_down().await {
                    break;
                }
                let cursor = self.hget(&self.pull_key(), "cursor").await?;
                let mut path = format!("v1/outpost/changes?limit={PULL_LIMIT}");
                if let Some(cursor) = cursor {
                    path.push_str("&cursor=");
                    path.push_str(&percent_encode_query(&cursor));
                }
                let changes: Changes = match self.request(Method::GET, &path, None, None).await {
                    Ok(changes) => changes,
                    // Only a rate limit clears on its own: any other client
                    // error would repeat forever.
                    Err(OutpostError::Status { status, .. })
                        if is_client_error(status) && status != 429 =>
                    {
                        return Err(OutpostError::RejectedPull);
                    }
                    Err(error) => return Err(error),
                };
                if changes.configuration_changed {
                    self.configure(super::client::ConfigureSource::Polar).await?;
                }
                // Past its lock, another instance may pull the same page:
                // only one counts its reset and its configuration change.
                if (changes.reset || changes.configuration_changed)
                    && !self.extend_lock(&self.pull_lock_key(), &token, PULL_LOCK_TTL).await?
                {
                    break;
                }
                if changes.reset {
                    let resets = self.hincrby(&self.pull_key(), "reset", 1).await?;
                    self.set_resets(Some(resets));
                }
                if changes.configuration_changed {
                    let revision = self.hincrby(&self.pull_key(), "configuration", 1).await?;
                    self.fleet.rcu(|fleet| {
                        let mut next = (**fleet).clone();
                        next.configuration_revision = Some(revision);
                        Arc::new(next)
                    });
                }
                // Each customer's snapshots apply in order; customers apply
                // side by side.
                type CustomerKey = (String, Option<String>, Option<String>);
                let mut customers: Vec<(CustomerKey, Vec<Snapshot>)> = Vec::new();
                for snapshot in &changes.changes {
                    let key = (
                        snapshot.reducer_id.clone(),
                        snapshot.customer_id.clone(),
                        snapshot.external_customer_id.clone(),
                    );
                    match customers.iter_mut().find(|(existing, _)| *existing == key) {
                        Some((_, snapshots)) => snapshots.push(snapshot.clone()),
                        None => customers.push((key, vec![snapshot.clone()])),
                    }
                }
                let resets = self.resets();
                {
                    let _applying = self.pipeline.applying.lock().await;
                    let limiter = Arc::new(Semaphore::new(PULL_CONCURRENCY));
                    let mut tasks: JoinSet<Result<(), OutpostError>> = JoinSet::new();
                    for (_, snapshots) in &customers {
                        let shared = self.clone();
                        let limiter = limiter.clone();
                        let renewer = renewer.clone();
                        let renewed = renewed.clone();
                        let snapshots = snapshots.clone();
                        tasks.spawn(async move {
                            let _permit = limiter.acquire_owned().await.expect("the limiter lives");
                            let mut result = Ok(());
                            for snapshot in &snapshots {
                                // A confirm waits on Polar: the lock is
                                // extended before each one.
                                if shared
                                    .receive_snapshot(snapshot, true, resets, Some(&renewer))
                                    .await?
                                    && let Err(error) = renewed.renew_throttled().await
                                {
                                    result = Err(error);
                                    break;
                                }
                            }
                            result
                        });
                    }
                    for grants_snapshot in &changes.grants {
                        let shared = self.clone();
                        let limiter = limiter.clone();
                        let grants_snapshot = grants_snapshot.clone();
                        tasks.spawn(async move {
                            let _permit = limiter.acquire_owned().await.expect("the limiter lives");
                            shared.receive_grants(&grants_snapshot, true, resets).await?;
                            Ok(())
                        });
                    }
                    let mut failure = Ok(());
                    while let Some(joined) = tasks.join_next().await {
                        let joined = joined.expect("an apply task does not panic");
                        if joined.is_err() && failure.is_ok() {
                            tasks.abort_all();
                            failure = joined;
                        }
                    }
                    failure?;
                }
                let pulled_at = now_ms();
                let committed = self
                    .call_script(
                        &COMMIT_PULL,
                        &[self.pull_key(), self.pull_lock_key()],
                        &[
                            token.clone(),
                            changes.cursor.clone(),
                            pulled_at.to_string(),
                            ((changes.next_poll_in * 1000.0).round() as i64).to_string(),
                            if changes.has_more { String::new() } else { "1".to_owned() },
                        ],
                    )
                    .await?;
                let committed = opt_i64(&committed).unwrap_or(0) == 1;
                if committed {
                    // One commit, one move of the pull's cells. Polar's
                    // interval is fractional seconds; it converts to the
                    // fleet's milliseconds once, here.
                    let interval = (changes.next_poll_in * 1000.0).round() as i64;
                    self.fleet.rcu(|fleet| {
                        let mut next = (**fleet).clone();
                        next.pulled(pulled_at);
                        next.pull_interval = interval;
                        next.pull_retry_at = 0;
                        Arc::new(next)
                    });
                }
                released = !committed || !changes.has_more;
                if released {
                    break;
                }
            }
            Ok(())
        }
        .await;
        if !released {
            let _ = self.release_lock(&self.pull_lock_key(), &token).await;
        }
        pulled
    }

    /// Another instance holds the pull: it has ended, pulled or failed, once
    /// its lock is gone.
    async fn wait_for_pull(self: &Arc<Self>) -> Result<(), OutpostError> {
        let deadline = Instant::now() + Duration::from_secs(TIMEOUT);
        while self.exists(&self.pull_lock_key()).await? != 0 {
            if Instant::now() >= deadline {
                break;
            }
            sleep(Duration::from_millis(POLL_INTERVAL)).await;
        }
        self.load_pull().await
    }

    /// The pulling instance relays the fleet's telemetry, one request per
    /// kind: protobuf messages concatenate into one whose repeated fields
    /// add up. A batch Polar refused goes first; otherwise the list moves
    /// aside, and exports written meanwhile start a new one. One Polar
    /// refused would be refused again.
    pub(super) async fn relay_telemetry(self: &Arc<Self>) -> Result<(), OutpostError> {
        if !self.telemetry.is_enabled() {
            return Ok(());
        }
        let lock_key = format!("{}:telemetry:lock", self.prefix());
        let Some(_token) = self.take_lock(&lock_key, RELAY_LOCK_TTL).await? else {
            // Another instance relays: this one's exports wait for its own
            // pull's turn.
            return Ok(());
        };
        for (kind, path) in
            [("spans", "/v1/outpost/telemetry"), ("metrics", "/v1/outpost/telemetry/metrics")]
        {
            let key = self.telemetry_key(kind);
            let batch = format!("{key}:relaying");
            // A batch Polar failed goes first; otherwise the list moves
            // aside, and exports written meanwhile start a new one.
            if self.exists(&batch).await? == 0 {
                let _ = self.rename(&key, &batch).await?;
            }
            let exports = self.lrange(&batch).await?;
            if exports.is_empty() {
                continue;
            }
            // Protobuf messages concatenate into one body.
            let body = exports.concat();
            let status = self.polar.endpoint.send_protobuf(path, bytes::Bytes::from(body)).await?;
            // One Polar refused would be refused again.
            if status < 500 && status != 429 {
                let _ = self.delete(&batch).await?;
            }
        }
        let _ = self.release_lock(&lock_key, &_token).await;
        Ok(())
    }

    /// Reports the shared store's size, whatever else the merchant keeps
    /// in it.
    async fn report_redis_size(self: &Arc<Self>) {
        let memory = self.redis_info_memory().await;
        let keys = self.dbsize().await;
        if let (Some(memory), Some(keys)) = (memory, keys) {
            self.telemetry.record_gauges(memory, keys);
        }
    }

    async fn rename(self: &Arc<Self>, from: &str, to: &str) -> Result<(), OutpostError> {
        let mut connection = self.connection().await?;
        let result =
            redis::cmd("RENAME").arg(from).arg(to).query_async::<RedisValue>(&mut connection).await;
        self.check_redis(result).await.map(|_| ())
    }

    async fn lrange(self: &Arc<Self>, key: &str) -> Result<Vec<Vec<u8>>, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("LRANGE")
            .arg(key)
            .arg(0)
            .arg(-1)
            .query_async::<RedisValue>(&mut connection)
            .await;
        let value = self.check_redis(result).await?;
        Ok(array(value)
            .into_iter()
            .map(|v| match v {
                RedisValue::BulkString(bytes) => bytes.to_vec(),
                _ => Vec::new(),
            })
            .collect())
    }

    async fn redis_info_memory(self: &Arc<Self>) -> Option<u64> {
        let mut connection = self.connection().await.ok()?;
        let result =
            redis::cmd("INFO").arg("memory").query_async::<RedisValue>(&mut connection).await;
        let info = opt_string(&self.check_redis(result).await.ok()?)?;
        // `used_memory:NNN` in the INFO reply, one per line.
        for line in info.lines() {
            if let Some(value) = line.strip_prefix("used_memory:") {
                return value.trim().parse().ok();
            }
        }
        None
    }

    async fn dbsize(self: &Arc<Self>) -> Option<u64> {
        let mut connection = self.connection().await.ok()?;
        let result = redis::cmd("DBSIZE").query_async::<u64>(&mut connection).await;
        self.check_redis(result).await.ok()
    }
}

/// Brings the connection back, one bounded wait apart, until Redis answers.
pub(super) async fn reconnect<S, B>(shared: Arc<Shared<S>>)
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
    let mut failures = 0u32;
    loop {
        if !shared.lifecycle.running.load(Ordering::SeqCst) || shared.shutting_down().await {
            return;
        }
        let answered = match shared.store.redis.get_multiplexed_async_connection().await {
            Ok(mut connection) => {
                match redis::cmd("PING").query_async::<redis::Value>(&mut connection).await {
                    Ok(_) => Some(connection),
                    Err(_) => None,
                }
            }
            Err(_) => None,
        };
        if let Some(connection) = answered {
            *shared.store.conn.write().await = Some(connection);
            shared.store.available.store(true, Ordering::SeqCst);
            // A restarted server lost its script cache: load it again so a
            // later call is one EVALSHA.
            let _ = shared.prewarm_scripts().await;
            return;
        }
        failures += 1;
        let delay = (0.1_f64 * 2_f64.powi(failures.min(16) as i32 - 1)).min(2.0);
        sleep(Duration::from_secs_f64(delay)).await;
    }
}

/// A long-running process pulls on time, reads or not.
pub(super) async fn pull_on_time<S, B>(shared: Arc<Shared<S>>, mut shutdown: watch::Receiver<bool>)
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
    loop {
        tokio::select! {
            biased;
            // Close takes precedence over the timer: once it signalled, no
            // last refresh starts.
            _ = shutdown.changed() => return,
            _ = sleep(Duration::from_secs(PULL_CHECK_INTERVAL)) => {}
        }
        if let Err(error) = shared.refresh().await {
            // A Redis that does not answer does not stop the loop; any other
            // failure here stopped upstream's task group.
            if !matches!(error, OutpostError::Redis(_) | OutpostError::RedisLost) {
                return;
            }
        }
    }
}

/// A long-running process flushes its telemetry on time, reads or not.
#[cfg(feature = "usage-tracking-telemetry")]
pub(super) async fn report_on_time<S, B>(
    shared: Arc<Shared<S>>,
    mut shutdown: watch::Receiver<bool>,
) where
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
    loop {
        tokio::select! {
            biased;
            _ = shutdown.changed() => return,
            _ = sleep(Duration::from_secs(REPORT_INTERVAL)) => {}
        }
        shared.push_telemetry().await;
    }
}
