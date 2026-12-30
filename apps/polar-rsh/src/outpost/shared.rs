//! The client state every background task shares: the two snapshot cells,
//! the single-flight events, the lock renewers, and the module's private
//! helpers.

use std::{
    collections::HashMap,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use arc_swap::ArcSwap;
use redis::Value as RedisValue;
use serde_json::{Value as JsonValue, json};
use sha2::Digest;
use tokio::{
    sync::{Mutex as AsyncMutex, RwLock as AsyncRwLock, watch},
    task::JoinHandle,
};

use super::{
    CONFIRM_TIMEOUT, KEY_VERSION, PULL_INTERVAL, RequestBody, SNAPSHOT_TIMEOUT,
    endpoint::PolarEndpoint,
    errors::OutpostError,
    reducer::{Reducer, ReducerMatcher},
    telemetry::Telemetry,
    wire::{ConfigurationBenefit, JsonNumber},
};

/// An event waiters can await until it is set. Plays upstream's
/// `anyio.Event`.
#[derive(Debug)]
pub(super) struct FetchEvent {
    set: watch::Sender<bool>,
}

impl FetchEvent {
    pub(super) fn new() -> Self {
        let (set, _) = watch::channel(false);
        Self { set }
    }

    pub(super) fn trigger(&self) {
        let _ = self.set.send(true);
    }

    pub(super) async fn wait(&self) {
        let mut receiver = self.set.subscribe();
        let _ = receiver.wait_for(|set| *set).await;
    }
}

/// One shared look at the fleet's fetch count, `POLL_INTERVAL` apart. The
/// count rides the signal, as upstream's shared promise carries it to
/// every awaiter: no second cell to guard.
#[derive(Debug)]
pub(super) struct FetchedPoll {
    pub(super) done: watch::Sender<Option<Option<String>>>,
}

impl FetchedPoll {
    pub(super) async fn wait(&self) -> Option<Option<String>> {
        let mut receiver = self.done.subscribe();
        // A channel closed before its reply, as when the instance stopped
        // mid-poll, counts as no reply.
        let _ = receiver.wait_for(Option::is_some).await;
        (*receiver.borrow()).clone()
    }

    pub(super) fn finish(&self, count: Option<Option<String>>) {
        let _ = self.done.send(count);
    }
}

/// A Redis lock's renewal: extends it while its holder still owns it.
pub(super) struct LockRenewer<S> {
    pub(super) shared: Arc<Shared<S>>,
    pub(super) key: String,
    pub(super) token: String,
    pub(super) ttl: u64,
}

impl<S, B> LockRenewer<S>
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
    pub(super) async fn renew(&self) -> Result<(), OutpostError> {
        self.shared.extend_lock(&self.key, &self.token, self.ttl).await.map(|_| ())
    }
}

/// Extends a lock at most once per quarter of its time to live: it stays
/// held, and a page of snapshots does not cost a command each. The last
/// extension is one atomic — the check and the mark are a single
/// compare-and-swap, as upstream's synchronous closure is atomic by the
/// event loop — so a lost racer sees the winner's fresh mark and skips,
/// with no lock and nothing to poison.
pub(super) struct ThrottledRenewer<S> {
    inner: Arc<LockRenewer<S>>,
    /// Milliseconds since `anchor` of the last extension; zero before the
    /// first. Relaxed ordering suffices: nothing is published through the
    /// mark beyond the decision itself.
    extended: AtomicU64,
    anchor: Instant,
    ttl: Duration,
}

impl<S, B> ThrottledRenewer<S>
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
    /// `ttl` is the lock's time to live in seconds; the throttled renewal
    /// extends at most once per quarter of it.
    pub(super) fn new(inner: Arc<LockRenewer<S>>, ttl: u64) -> Self {
        Self {
            inner,
            extended: AtomicU64::new(0),
            anchor: Instant::now(),
            ttl: Duration::from_secs(ttl),
        }
    }

    pub(super) async fn renew_throttled(&self) -> Result<(), OutpostError> {
        let quarter = self.ttl.as_millis() as u64 / 4;
        let now = self.anchor.elapsed().as_millis() as u64;
        let last = self.extended.load(Ordering::Relaxed);
        let due = last == 0 || now - last >= quarter;
        // The mark races: whoever wins the exchange renews, and the losers
        // see its fresh mark, as a contender of the lock-based version
        // finds the mark already set.
        let renewed = due
            && self
                .extended
                .compare_exchange(last, now, Ordering::Relaxed, Ordering::Relaxed)
                .is_ok();
        if renewed {
            self.inner.renew().await?;
        }
        Ok(())
    }
}

/// The configuration this instance serves, swapped whole so every reader
/// sees one consistent copy: the reducers with their compiled matchers,
/// the benefits, and the key prefix they are stored under.
pub(super) struct ConfigState {
    pub(super) prefix: String,
    pub(super) reducers: Vec<Reducer>,
    pub(super) matchers: Vec<ReducerMatcher>,
    pub(super) benefits: HashMap<String, ConfigurationBenefit>,
}

impl Default for ConfigState {
    /// Before the first configuration: no reducers, no benefits, and the
    /// bare key prefix, so keys read and write before Polar answers.
    fn default() -> Self {
        Self {
            prefix: KEY_VERSION.to_owned(),
            reducers: Vec::new(),
            matchers: Vec::new(),
            benefits: HashMap::new(),
        }
    }
}

/// The fleet-scoped cells, read and written as one: the standing failure
/// and when it happened, the pull's clock, and the counts a read compares
/// its states against. The clock is integer milliseconds — the unit Redis
/// stores — so no value converts between representations, and every
/// comparison is exact.
#[derive(Clone)]
pub(super) struct FleetState {
    pub(super) failure: Option<OutpostError>,
    /// Milliseconds since the epoch.
    pub(super) failed_at: i64,
    pub(super) pulled_at: i64,
    /// Milliseconds between pulls.
    pub(super) pull_interval: i64,
    /// Milliseconds since the epoch before the fleet pulls again; zero
    /// holds nobody back.
    pub(super) pull_retry_at: i64,
    pub(super) resets: Option<i64>,
    pub(super) configuration_revision: Option<i64>,
}

impl Default for FleetState {
    /// No failure, no pull yet, and the default interval until Polar
    /// prescribes one.
    fn default() -> Self {
        Self {
            failure: None,
            failed_at: 0,
            pulled_at: 0,
            pull_interval: PULL_INTERVAL * 1000,
            pull_retry_at: 0,
            resets: None,
            configuration_revision: None,
        }
    }
}

impl FleetState {
    /// Records a pull at `at` (milliseconds since the epoch): a pull that
    /// succeeded since the failure, on this instance or another, ends it.
    pub(super) fn pulled(&mut self, at: i64) {
        self.pulled_at = at;
        if self.failure.is_some() && at > self.failed_at {
            self.failure = None;
        }
    }
}

/// A lock of one of the leaf cells (`queued`, `tasks`), recovered from a
/// poison: the segments that hold them are infallible, so the data is
/// sound even where a panic elsewhere left the lock poisoned.
pub(super) fn leaf<T>(result: std::sync::LockResult<T>) -> T {
    result.unwrap_or_else(|error| error.into_inner())
}

pub(super) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is past the epoch")
        .as_millis()
        .try_into()
        .expect("milliseconds since the epoch fit an i64")
}

/// A millisecond timestamp or interval as Redis stores it: the wire format
/// of the fleet's clock, parsed whole.
pub(super) fn millis(value: &str) -> Option<i64> {
    value.parse::<i64>().ok()
}

pub(super) fn json_number(value: f64) -> JsonNumber {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9.007_199_254_740_992e15 {
        JsonNumber::from(value as i64)
    } else {
        JsonNumber::from_f64(value).unwrap_or_else(|| JsonNumber::from(0))
    }
}

pub(super) fn opt_string(value: &RedisValue) -> Option<String> {
    match value {
        RedisValue::BulkString(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
        RedisValue::SimpleString(text) => Some(text.clone()),
        _ => None,
    }
}

pub(super) fn opt_i64(value: &RedisValue) -> Option<i64> {
    match value {
        RedisValue::Int(int) => Some(*int),
        other => opt_string(other).and_then(|text| text.parse().ok()),
    }
}

pub(super) fn array(value: RedisValue) -> Vec<RedisValue> {
    match value {
        RedisValue::Array(items) => items,
        RedisValue::Nil => Vec::new(),
        other => vec![other],
    }
}

pub(super) fn customer_arguments(customer: &str) -> JsonValue {
    let (kind, identifier) = customer.split_once(':').expect("customer keys carry a kind");
    match kind {
        "customer" => json!({ "customer_id": identifier }),
        _ => json!({ "external_customer_id": identifier }),
    }
}

pub(super) fn percent_encode_query(value: &str) -> String {
    const QUERY: &percent_encoding::AsciiSet =
        &percent_encoding::NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');
    percent_encoding::utf8_percent_encode(value, QUERY).to_string()
}

pub(super) fn is_client_error(status: u16) -> bool {
    (400..500).contains(&status)
}

/// The Polar side: where requests go, the organization's configuration as
/// this instance serves it, and the identity key the configuration caches
/// under.
pub(super) struct Polar<S> {
    pub(super) endpoint: PolarEndpoint<S>,
    pub(super) configuration: ArcSwap<ConfigState>,
    pub(super) configuration_key: String,
    pub(super) configured: AtomicBool,
}

/// The store: the Redis client, its live connection, and its availability.
pub(super) struct Store {
    pub(super) redis: redis::Client,
    pub(super) conn: AsyncRwLock<Option<redis::aio::MultiplexedConnection>>,
    pub(super) available: AtomicBool,
}

/// The reads' fetch machinery: the local queue of identities to ask Polar
/// for, the fetches in flight by identity, and the fleet's fetch-count poll
/// shared by every waiting read.
#[derive(Default)]
pub(super) struct Fetches {
    pub(super) queued: Mutex<Vec<String>>,
    pub(super) requesting: AsyncMutex<HashMap<String, Arc<FetchEvent>>>,
    pub(super) fetched_poll: AsyncMutex<Option<Arc<FetchedPoll>>>,
}

/// The instance's life: whether it serves, close's signal, and the running
/// background tasks.
#[derive(Default)]
pub(super) struct Lifecycle {
    pub(super) running: AtomicBool,
    pub(super) shutdown: AsyncMutex<Option<watch::Sender<bool>>>,
    pub(super) tasks: Mutex<Vec<JoinHandle<()>>>,
}

/// The snapshot pipeline's coordination: one pull at a time — the event
/// fires when the running pull ends — and applies, from a pull's pages or
/// a fetch batch alike, one at a time in order.
#[derive(Default)]
pub(super) struct Pipeline {
    pub(super) pulling: AsyncMutex<Option<Arc<FetchEvent>>>,
    pub(super) applying: AsyncMutex<()>,
}

/// The client state every background task shares: four meaning-structs —
/// the Polar side, the store, the reads' fetch machinery, the lifecycle —
/// around the fleet's one snapshot cell, the pipeline's coordination, and
/// the deadlines. The mutable groups are read-mostly
/// snapshot cells ([`ArcSwap`]): reads never queue behind anything, writes
/// are whole-snapshot swaps, and nothing can be poisoned. The single-flight
/// cells keep their async mutexes, as upstream's events and promise dedups;
/// the leaf mutexes hold infallible segments, so a poisoned one recovers
/// its data instead of cascading.
pub(super) struct Shared<S> {
    pub(super) polar: Polar<S>,
    pub(super) store: Store,
    pub(super) fleet: ArcSwap<FleetState>,
    pub(super) fetches: Fetches,
    pub(super) lifecycle: Lifecycle,
    pub(super) pipeline: Pipeline,
    /// The OpenTelemetry reporting: inert unless the feature and the
    /// environment leave it on.
    pub(super) telemetry: Telemetry,
    pub(super) snapshot_timeout: Duration,
    pub(super) confirm_timeout: Duration,
}

impl<S> Shared<S> {
    pub(super) fn new(
        endpoint: PolarEndpoint<S>,
        redis: redis::Client,
    ) -> Result<Self, OutpostError> {
        // Share configuration across instances using the same token: the
        // identity is what they send for the configuration, hashed as
        // upstream hashes it.
        let probe = endpoint.build(http::Method::GET, "v1/outpost/configuration", None)?;
        let identity = serde_json::to_vec(&serde_json::json!([
            probe.uri().to_string(),
            probe.headers().get(http::header::AUTHORIZATION).and_then(|value| value.to_str().ok()),
            probe.headers().get("Polar-Organization").and_then(|value| value.to_str().ok()),
        ]))
        .map_err(|error| OutpostError::BuildRequest(error.to_string()))?;
        let identity = super::reducer::hex(&sha2::Sha256::digest(&identity));
        Ok(Self {
            polar: Polar {
                endpoint,
                configuration: ArcSwap::from_pointee(ConfigState::default()),
                configuration_key: format!("{KEY_VERSION}:configuration:{identity}"),
                configured: AtomicBool::new(false),
            },
            store: Store { redis, conn: AsyncRwLock::new(None), available: AtomicBool::new(false) },
            fleet: ArcSwap::from_pointee(FleetState::default()),
            fetches: Fetches::default(),
            lifecycle: Lifecycle::default(),
            pipeline: Pipeline::default(),
            telemetry: Telemetry::default(),
            snapshot_timeout: Duration::from_secs(SNAPSHOT_TIMEOUT),
            confirm_timeout: Duration::from_secs(CONFIRM_TIMEOUT),
        })
    }

    pub(super) fn prefix(&self) -> String {
        self.polar.configuration.load().prefix.clone()
    }

    pub(super) fn pull_key(&self) -> String {
        format!("{}:pull", self.prefix())
    }

    pub(super) fn cold_key(&self) -> String {
        format!("{}:cold", self.prefix())
    }

    pub(super) fn cold_lock_key(&self) -> String {
        format!("{}:cold:lock", self.prefix())
    }

    pub(super) fn pull_lock_key(&self) -> String {
        format!("{}:pull:lock", self.prefix())
    }

    pub(super) fn missing_key(&self, identity: &str) -> String {
        format!("{}:missing:{identity}", self.prefix())
    }

    pub(super) fn fetch_key(&self, identity: &str) -> String {
        format!("{}:fetch:{identity}", self.prefix())
    }

    pub(super) fn reducers(&self) -> Vec<Reducer> {
        self.polar.configuration.load().reducers.clone()
    }

    pub(super) fn resets(&self) -> Option<i64> {
        self.fleet.load().resets
    }

    pub(super) fn set_resets(&self, resets: Option<i64>) {
        self.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.resets = resets;
            Arc::new(next)
        });
    }

    pub(super) fn configuration_revision(&self) -> Option<i64> {
        self.fleet.load().configuration_revision
    }

    pub(super) fn connected(&self) -> bool {
        self.fleet.load().failure.is_none()
            && self.store.available.load(Ordering::SeqCst)
            && self.polar.configured.load(Ordering::SeqCst)
    }

    /// Whether close signalled: a loop that reads this leaves at its next
    /// boundary, releasing the lock it holds, as upstream's cancelled tasks
    /// unwind through their finally blocks.
    pub(super) async fn shutting_down(&self) -> bool {
        self.lifecycle.shutdown.lock().await.as_ref().is_some_and(|sender| *sender.borrow())
    }

    pub(super) fn fail(&self, error: OutpostError) {
        let failure = if matches!(
            error,
            OutpostError::Refused
                | OutpostError::Stopped
                | OutpostError::RejectedPull
                | OutpostError::RedisUnavailable
                | OutpostError::RedisLost
                | OutpostError::NotReady
                | OutpostError::NotReadyExtremum
        ) {
            error
        } else {
            OutpostError::Stopped
        };
        self.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.failure = Some(failure.clone());
            next.failed_at = now_ms();
            Arc::new(next)
        });
    }

    pub(super) fn fail_unless_transient(&self, error: OutpostError) {
        if !error.is_transient() {
            self.fail(error);
        }
    }

    pub(super) fn spawn_task<F>(&self, future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        let handle = tokio::spawn(future);
        let mut tasks = leaf(self.lifecycle.tasks.lock());
        tasks.retain(|handle| !handle.is_finished());
        tasks.push(handle);
    }
}
