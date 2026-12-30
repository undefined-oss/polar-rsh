//! The reads: a customer's states and grants out of the shared Lua, the
//! cold customers' fleet fetch, and the batched asks of Polar.

use std::{sync::Arc, time::Duration};

use http::Method;
use redis::Value as RedisValue;
use serde_json::{Value as JsonValue, json};
use tokio::{
    sync::Semaphore,
    task::JoinSet,
    time::{Instant, sleep},
};

use super::{
    FETCH_BATCH_WINDOW, FETCH_CONCURRENCY, FETCH_RETRY_DELAY, POLL_INTERVAL, PULL_CONCURRENCY,
    RequestBody, SNAPSHOT_BATCH, TIMEOUT,
    errors::OutpostError,
    reducer::Reducer,
    scripts::{READ_GRANTS, READ_STATES},
    shared::{
        FetchEvent, FetchedPoll, LockRenewer, Shared, ThrottledRenewer, array, customer_arguments,
        is_client_error, leaf, millis, now_ms, opt_i64, opt_string,
    },
    state::{ReducerState, decode_state, is_ready},
};

/// The outcome of a grants check: the benefit held, none, or an unknown
/// customer.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Held {
    Benefit(String),
    None,
    UnknownCustomer,
}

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
    /// Reads the customer's states from Redis. One Polar has no snapshot of
    /// yet is asked for once, then read again each time the fleet ends a
    /// fetch.
    pub(super) async fn read(
        self: &Arc<Self>,
        customer: &str,
        reducers: &[Reducer],
        statistics: &[String],
    ) -> Result<Vec<Option<ReducerState>>, OutpostError> {
        let deadline = Instant::now() + self.snapshot_timeout;
        let (mut states, mut fetched) = self.load(customer, reducers, statistics).await?;
        // Polar sends no snapshot without a connection.
        if !self.connected() {
            return Ok(states);
        }
        // A state confirmed before the last reset serves the read while
        // Polar confirms it again.
        for (reducer, state) in reducers.iter().zip(&states) {
            if !is_ready(state) || self.is_stale(state) {
                self.fetch(&format!("{customer}:{}", reducer.id)).await;
            }
        }
        while !states.iter().all(is_ready) && Instant::now() < deadline {
            let mut count = fetched.clone();
            while count == fetched && Instant::now() < deadline {
                count = self.next_fetched_count().await?;
            }
            let reloaded = self.load(customer, reducers, statistics).await?;
            states = reloaded.0;
            fetched = reloaded.1;
        }
        Ok(states)
    }

    /// One command: each reducer's state, with only the statistics the read
    /// adds up, unless Polar does not know the customer, and the fleet's
    /// fetch count.
    async fn load(
        self: &Arc<Self>,
        customer: &str,
        reducers: &[Reducer],
        statistics: &[String],
    ) -> Result<(Vec<Option<ReducerState>>, Option<String>), OutpostError> {
        self.require_running().await?;
        let mut keys: Vec<String> = Vec::new();
        for reducer in reducers {
            let identity = format!("{customer}:{}", reducer.id);
            keys.push(format!("{}:state:{identity}", self.prefix()));
            keys.push(self.missing_key(&identity));
        }
        keys.push(self.pull_key());
        let result = self.call_script(&READ_STATES, &keys, statistics).await?;
        let mut reads = array(result);
        let fetched = reads.pop().and_then(|value| opt_string(&value));
        let resets = reads.pop().and_then(|value| opt_i64(&value));
        self.set_resets(resets);
        let now = now_ms();
        let mut states = Vec::with_capacity(reads.len());
        for read in reads {
            let mut entry = array(read).into_iter();
            let retry_at = entry.next().and_then(|value| opt_string(&value));
            let known = match retry_at.as_deref().and_then(millis) {
                Some(retry_at) => retry_at <= now,
                None => true,
            };
            let kept = entry
                .next()
                .map(|kept| array(kept).iter().filter_map(opt_string).collect::<Vec<String>>())
                .unwrap_or_default();
            if !known {
                states.push(None);
            } else {
                states.push(Some(decode_state(&kept)?));
            }
        }
        Ok((states, fetched))
    }

    /// The fleet counts the batches of cold customers it fetched. One look
    /// every `POLL_INTERVAL`, whatever the number of reads waiting on this
    /// instance.
    async fn next_fetched_count(self: &Arc<Self>) -> Result<Option<String>, OutpostError> {
        let shared = self.clone();
        if let Some(poll) = self.fetches.fetched_poll.lock().await.clone() {
            return Ok(poll.wait().await.flatten());
        }
        let (done, _) = tokio::sync::watch::channel(None);
        let poll = Arc::new(FetchedPoll { done });
        *self.fetches.fetched_poll.lock().await = Some(poll.clone());
        let count = async {
            sleep(Duration::from_millis(POLL_INTERVAL)).await;
            shared.require_running().await?;
            shared.hget(&shared.pull_key(), "fetched").await
        }
        .await;
        let reported = count.clone().ok();
        let mut current = self.fetches.fetched_poll.lock().await;
        if current.as_ref().is_some_and(|active| Arc::ptr_eq(active, &poll)) {
            *current = None;
        }
        drop(current);
        poll.finish(reported);
        count
    }

    /// Reads the customer's grants like its states: asked for once, then
    /// read again each time the fleet ends a fetch. The granted benefit's
    /// ID, `None` when none is held, or an unknown customer.
    pub(super) async fn read_grants(
        self: &Arc<Self>,
        customer: &str,
        fields: &[String],
    ) -> Result<Held, OutpostError> {
        let deadline = Instant::now() + self.snapshot_timeout;
        let identity = format!("{customer}:grants");
        let keys = vec![
            format!("{}:grants:{customer}", self.prefix()),
            self.missing_key(&identity),
            self.pull_key(),
        ];
        let mut asked = false;
        loop {
            let result = self.call_script(&READ_GRANTS, &keys, fields).await?;
            let reply = array(result);
            let retry_at = reply.first().and_then(opt_string);
            let ready = reply.get(1).and_then(opt_string).is_some();
            let grants_reset = reply.get(2).and_then(opt_i64);
            let held = reply.get(3).and_then(opt_string);
            let resets = reply.get(4).and_then(opt_i64);
            let fetched = reply.get(5).and_then(opt_string);
            self.set_resets(resets);
            if let Some(retry_at) = retry_at.as_deref().and_then(millis)
                && retry_at > now_ms()
            {
                return Ok(Held::UnknownCustomer);
            }
            // Grants confirmed before the last reset serve the check while
            // Polar confirms them again.
            let stale = grants_reset != resets;
            if !asked && self.connected() && (!ready || stale) {
                asked = true;
                self.fetch(&identity).await;
            }
            if ready {
                return Ok(match held {
                    Some(held) => Held::Benefit(held),
                    None => Held::None,
                });
            }
            if !self.connected() || Instant::now() >= deadline {
                return Err(OutpostError::NotReady);
            }
            let mut count = fetched.clone();
            while count == fetched && Instant::now() < deadline {
                count = self.next_fetched_count().await?;
            }
        }
    }

    pub(super) fn is_stale(&self, state: &Option<ReducerState>) -> bool {
        match state {
            Some(state) => state.confirmed_after_resets != self.resets(),
            None => false,
        }
    }

    /// Queues the identity once. The instance holding the cold lock asks
    /// Polar for the fleet's cold customers together and applies their
    /// states and grants.
    pub(super) async fn fetch(self: &Arc<Self>, identity: &str) -> Arc<FetchEvent> {
        let mut requesting = self.fetches.requesting.lock().await;
        if let Some(fetching) = requesting.get(identity) {
            return fetching.clone();
        }
        let fetching = Arc::new(FetchEvent::new());
        requesting.insert(identity.to_owned(), fetching.clone());
        drop(requesting);
        let mut queued = leaf(self.fetches.queued.lock());
        let was_empty = queued.is_empty();
        queued.push(identity.to_owned());
        drop(queued);
        if was_empty {
            let shared = self.clone();
            self.spawn_task(async move {
                shared.fetch_queued().await;
            });
        }
        fetching
    }

    /// Takes the queued identities to Polar, marks them fetched in Redis,
    /// and asks for the fleet's cold customers.
    async fn fetch_queued(self: Arc<Self>) {
        tokio::task::yield_now().await;
        let queued: Vec<String> = leaf(self.fetches.queued.lock()).drain(..).collect();
        let result: Result<(), OutpostError> = async {
            self.require_running().await?;
            // A customer already queued or asked for stays out of the queue
            // until Polar answers.
            let mut pipe = redis::pipe();
            for identity in &queued {
                pipe.cmd("SET")
                    .arg(self.fetch_key(identity))
                    .arg(1)
                    .arg("PX")
                    .arg(TIMEOUT * 1000)
                    .arg("NX");
            }
            let marked = {
                let mut connection = self.connection().await?;
                self.check_redis(pipe.query_async::<Vec<RedisValue>>(&mut connection).await).await?
            };
            let identities: Vec<&String> = queued
                .iter()
                .zip(&marked)
                .filter(|(_, marked)| !matches!(marked, RedisValue::Nil))
                .map(|(identity, _)| identity)
                .collect();
            if !identities.is_empty() {
                let mut connection = self.connection().await?;
                let mut command = redis::cmd("SADD");
                command.arg(self.cold_key());
                for identity in &identities {
                    command.arg(identity);
                }
                self.check_redis(command.query_async::<RedisValue>(&mut connection).await)
                    .await
                    .map(|_| ())?;
            }
            self.drain_cold().await
        }
        .await;
        if let Err(error) = result {
            self.fail_unless_transient(error);
        }
        for identity in &queued {
            if let Some(fetching) = self.fetches.requesting.lock().await.remove(identity) {
                fetching.trigger();
            }
        }
    }

    /// Once it lets go of the lock, the instance looks again: a customer
    /// queued while it held the lock is not left behind.
    async fn drain_cold(self: &Arc<Self>) -> Result<(), OutpostError> {
        self.require_running().await?;
        loop {
            // Close needs no new lock round: the drainer lets go here.
            if self.shutting_down().await {
                return Ok(());
            }
            let Some(token) = self.take_lock(&self.cold_lock_key(), TIMEOUT).await? else {
                return Ok(());
            };
            let renewer = Arc::new(LockRenewer {
                shared: self.clone(),
                key: self.cold_lock_key(),
                token: token.clone(),
                ttl: TIMEOUT,
            });
            let drained: Result<(), OutpostError> = async {
                sleep(Duration::from_millis(FETCH_BATCH_WINDOW)).await;
                loop {
                    // Close frees the cold lock promptly, as upstream's
                    // cancelled drainer releases it in a finally block.
                    if self.shutting_down().await {
                        break;
                    }
                    let mut batches: Vec<Vec<String>> = Vec::new();
                    while batches.len() < FETCH_CONCURRENCY {
                        let mut connection = self.connection().await?;
                        let popped = redis::cmd("SPOP")
                            .arg(self.cold_key())
                            .arg(SNAPSHOT_BATCH)
                            .query_async::<RedisValue>(&mut connection)
                            .await;
                        let popped = self.check_redis(popped).await?;
                        let identities: Vec<String> =
                            array(popped).iter().filter_map(opt_string).collect();
                        if identities.is_empty() {
                            break;
                        }
                        batches.push(identities);
                    }
                    if batches.is_empty() {
                        break;
                    }
                    self.extend_lock(&self.cold_lock_key(), &token, TIMEOUT).await?;
                    // A few batches at once: the cold start lasts as long as
                    // the slowest, not their sum.
                    let mut tasks: JoinSet<Result<(), OutpostError>> = JoinSet::new();
                    for identities in batches {
                        let shared = self.clone();
                        let renewer = renewer.clone();
                        tasks.spawn(async move { shared.fetch_batch(identities, renewer).await });
                    }
                    let mut failure = Ok(());
                    while let Some(joined) = tasks.join_next().await {
                        let joined = joined.expect("a fetch task does not panic");
                        if joined.is_err() && failure.is_ok() {
                            tasks.abort_all();
                            failure = joined;
                        }
                    }
                    failure?;
                }
                Ok(())
            }
            .await;
            let _ = self.release_lock(&self.cold_lock_key(), &token).await;
            drained?;
            if self.card(&self.cold_key()).await? == 0 {
                return Ok(());
            }
        }
    }

    /// Asks Polar for one batch of cold customers and applies what it
    /// answers.
    async fn fetch_batch(
        self: &Arc<Self>,
        identities: Vec<String>,
        renewer: Arc<LockRenewer<S>>,
    ) -> Result<(), OutpostError> {
        self.require_running().await?;
        // Its clock starts with the batch: a slow fetch does not push back
        // the first extension.
        let renewed = Arc::new(ThrottledRenewer::new(renewer.clone(), TIMEOUT));
        let result: Result<(), OutpostError> = async {
            let mut requested: Vec<JsonValue> = Vec::new();
            let mut grants: Vec<JsonValue> = Vec::new();
            for identity in &identities {
                let (customer, of) = identity.rsplit_once(':').expect("identities carry a reducer");
                if of == "grants" {
                    grants.push(customer_arguments(customer));
                } else {
                    let mut identity = customer_arguments(customer);
                    identity
                        .as_object_mut()
                        .expect("customer arguments are objects")
                        .insert("reducer_id".to_owned(), JsonValue::String(of.to_owned()));
                    requested.push(identity);
                }
            }
            let resets = self.resets();
            let deadline = Instant::now() + self.snapshot_timeout;
            let snapshots =
                self.ask("v1/outpost/meter-usage", requested, &renewer, deadline).await?;
            let granted = self.ask("v1/outpost/benefit-grants", grants, &renewer, deadline).await?;
            // Side by side, as a pulled page: one instance applies the
            // snapshots of the fleet.
            let _applying = self.pipeline.applying.lock().await;
            let limiter = Arc::new(Semaphore::new(PULL_CONCURRENCY));
            let mut tasks: JoinSet<Result<(), OutpostError>> = JoinSet::new();
            for snapshot in snapshots {
                let shared = self.clone();
                let limiter = limiter.clone();
                let renewer = renewer.clone();
                let renewed = renewed.clone();
                tasks.spawn(async move {
                    let _permit = limiter.acquire_owned().await.expect("the limiter lives");
                    if shared.receive_snapshot(&snapshot, false, resets, Some(&renewer)).await? {
                        renewed.renew_throttled().await?;
                    }
                    Ok(())
                });
            }
            for grants_snapshot in granted {
                let shared = self.clone();
                let limiter = limiter.clone();
                let renewed = renewed.clone();
                tasks.spawn(async move {
                    let _permit = limiter.acquire_owned().await.expect("the limiter lives");
                    if shared.receive_grants(&grants_snapshot, false, resets).await? {
                        renewed.renew_throttled().await?;
                    }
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
            failure
        }
        .await;
        // Its reads still wait: whether the batch reached Polar or not, the
        // fetch keys go and the fleet learns another batch ended.
        let _cleanup = async {
            let mut pipe = redis::pipe();
            for identity in &identities {
                pipe.cmd("DEL").arg(self.fetch_key(identity));
            }
            pipe.cmd("HINCRBY").arg(self.pull_key()).arg("fetched").arg(1);
            if let Ok(mut connection) = self.connection().await {
                let result: Result<Vec<RedisValue>, redis::RedisError> =
                    pipe.query_async(&mut connection).await;
                let _ = result;
            }
        }
        .await;
        result
    }

    /// Its reads still wait: a failure that may pass is asked for again
    /// until they give up.
    async fn ask<T: serde::de::DeserializeOwned>(
        self: &Arc<Self>,
        path: &str,
        identities: Vec<JsonValue>,
        renewer: &LockRenewer<S>,
        deadline: Instant,
    ) -> Result<Vec<T>, OutpostError> {
        if identities.is_empty() {
            return Ok(Vec::new());
        }
        let mut delay = FETCH_RETRY_DELAY;
        loop {
            let body = json!({ "identities": identities });
            let body = serde_json::to_vec(&body)
                .map_err(|error| OutpostError::DecodeResponse(error.to_string()))?;
            match self.request(Method::POST, path, Some(body), None).await {
                Ok(answer) => return Ok(answer),
                Err(error @ OutpostError::Status { status, retry_after }) => {
                    // Only a rate limit clears on its own: any other client
                    // error would repeat forever.
                    if is_client_error(status) && status != 429 {
                        return Err(error);
                    }
                    // Polar's `Retry-After` is seconds; the local delay is
                    // milliseconds.
                    let wait =
                        retry_after.map(|seconds| (seconds * 1000.0) as u64).unwrap_or(delay);
                    if Instant::now() + Duration::from_millis(wait) >= deadline {
                        return Err(error);
                    }
                    sleep(Duration::from_millis(wait)).await;
                    renewer.renew().await?;
                    delay = delay.saturating_mul(2);
                }
                Err(error @ (OutpostError::Http(_) | OutpostError::Timeout)) => {
                    if Instant::now() + Duration::from_millis(delay) >= deadline {
                        return Err(error);
                    }
                    sleep(Duration::from_millis(delay)).await;
                    renewer.renew().await?;
                    delay = delay.saturating_mul(2);
                }
                Err(error) => return Err(error),
            }
        }
    }
}
