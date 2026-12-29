//! The Outpost client: reduces events locally in Redis, pulls snapshots and
//! benefit grants from Polar, and answers reads while Polar is unreachable.
//!
//! This is a port of Polar's upstream Python and TypeScript clients. Their
//! structure is kept method by method, so the vendored cross-language
//! scenario harness — the executable specification — passes unchanged
//! against this client. What the harness does not exercise is not ported:
//! telemetry (it runs with telemetry off), the buffered-ingest settlement
//! callbacks, and applying `customer.state_changed` webhooks.

use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use arc_swap::ArcSwap;
use http::{Method, StatusCode};
use http_body_util::BodyExt;
use redis::{Value as RedisValue, aio::MultiplexedConnection};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as JsonValue, json};
use sha2::{Digest, Sha256};
use tokio::{
    sync::{Mutex as AsyncMutex, RwLock as AsyncRwLock, Semaphore, watch},
    task::{JoinHandle, JoinSet},
    time::{Instant, sleep},
};
use tower::ServiceExt;
use url::Url;

use super::{
    CONFIRM_BATCH, CONFIRM_TIMEOUT, FETCH_BATCH_WINDOW, FETCH_CONCURRENCY, FETCH_RETRY_DELAY,
    KEY_VERSION, MAX_PULL_RETRY_DELAY, POLL_INTERVAL, PULL_CHECK_INTERVAL, PULL_CONCURRENCY,
    PULL_INTERVAL, PULL_LIMIT, PULL_LOCK_TTL, PULL_RETRY_DELAY, RequestBody, SNAPSHOT_BATCH,
    SNAPSHOT_TIMEOUT, TIMEOUT, UNCONFIRMED,
    errors::{OutpostError, is_lost},
    event::{EventInput, customer_key},
    reducer::{
        Reducer, ReducerKind, ReducerMatcher, ReducerMeter, format_num, get_bucket_start,
        last_entry, match_event, unique_values, with_matchers,
    },
    scripts::{
        APPLY_GRANTS, APPLY_SNAPSHOT, BACKOFF, COMMIT_PULL, CONFIRM, EXTEND_LOCK, LuaScript,
        PREPARE_SNAPSHOT, READ_GRANTS, READ_STATES, RELEASE_LOCK, WRITE_BUCKET,
    },
    state::{ReducerState, consumed_units, decode_state, is_ready, statistics_of},
};

/// The API version Outpost names in its requests' `Polar-Version` header.
///
/// Outpost rides its own routes (`/v1/outpost/...`), independent of the
/// generated API versions: this constant is the version those routes were
/// ported against, not a feature the module depends on. A fleet running
/// another version overrides it with [`OutpostBuilder::polar_version`].
pub const POLAR_VERSION: &str = "2026-10";

/// A bearer credential for Outpost, built from the same raw token the
/// generated clients' `AccessToken` types wrap.
///
/// [`Debug`] and [`Display`] redact the credential; [`Self::to_header`] uses
/// its actual value.
#[derive(Clone, PartialEq, Eq)]
pub struct AccessToken(String);
/// The error [`AccessToken::try_new`] raises for an empty token.
#[derive(Debug, PartialEq, Eq)]
pub struct AccessTokenValidationError;
impl std::fmt::Display for AccessTokenValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("access token can't be empty")
    }
}
impl std::error::Error for AccessTokenValidationError {}
impl AccessToken {
    /// Prefix a nonempty raw token with `Bearer `.
    ///
    /// HTTP header validation is deferred to [`Self::to_header`].
    ///
    /// # Errors
    /// Returns [`AccessTokenValidationError`] if `token` is empty.
    pub fn try_new(token: &str) -> Result<Self, AccessTokenValidationError> {
        if token.is_empty() {
            return Err(AccessTokenValidationError);
        }
        Ok(Self(format!("Bearer {token}")))
    }

    /// Convert the credential into an authorization header marked as
    /// sensitive.
    ///
    /// # Errors
    /// Returns an error if the credential contains invalid HTTP header
    /// characters.
    pub fn to_header(&self) -> Result<http::HeaderValue, http::header::InvalidHeaderValue> {
        let mut header = http::HeaderValue::from_str(&self.0)?;
        header.set_sensitive(true);
        Ok(header)
    }
}
impl std::fmt::Display for AccessToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Bearer [REDACTED]")
    }
}
impl std::fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Bearer [REDACTED]")
    }
}
impl TryFrom<String> for AccessToken {
    type Error = AccessTokenValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        AccessToken::try_new(value.as_ref())
    }
}
impl core::str::FromStr for AccessToken {
    type Err = AccessTokenValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        AccessToken::try_new(value)
    }
}

/// Polar's configuration of an organization's reducers, as the
/// `/v1/outpost/configuration` route answers.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub(crate) struct Configuration {
    pub organization_id: String,
    #[serde(default)]
    pub reducers: Vec<Reducer>,
    /// Every version of the organization's benefits.
    #[serde(default)]
    pub benefits: Vec<ConfigurationBenefit>,
}

/// A benefit as the configuration carries it.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ConfigurationBenefit {
    pub id: String,
    pub external_id: Option<String>,
    #[serde(default)]
    pub metadata: Map<String, JsonValue>,
}

/// Polar's totals of a customer's usage before a cutoff.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Snapshot {
    pub reducer_id: String,
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub customer_exists: bool,
    /// Whether the customer is billed on the reducer's meter version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_billed: Option<bool>,
    pub version: i64,
    /// The last instant Polar's totals cover; bucket starts are
    /// microseconds.
    pub cold_until: i64,
    pub count: i64,
    pub sum: JsonNumber,
    pub min: Option<JsonNumber>,
    pub max: Option<JsonNumber>,
    /// A unique reducer's values: their 16-byte hashes in base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_hashes: Option<String>,
    /// A last reducer's latest value, and its event's timestamp in
    /// microseconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last: Option<JsonNumber>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_at: Option<i64>,
}

/// A JSON number, keeping its integer-ness.
pub type JsonNumber = serde_json::Number;

fn number_value(number: &JsonNumber) -> f64 {
    number.as_f64().unwrap_or_default()
}

/// Polar's answer about the pending events a snapshot counts.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Confirmed {
    pub ids: Vec<String>,
    /// Read with the ids: it counts exactly those.
    pub snapshot: Snapshot,
}

/// A benefit a customer holds.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SnapshotBenefit {
    pub id: String,
    pub external_id: Option<String>,
    /// Both `None` for a grant to the customer, which counts for each of
    /// its members.
    pub member_id: Option<String>,
    pub external_member_id: Option<String>,
}

/// Polar's snapshot of a customer's granted benefits.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GrantsSnapshot {
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub customer_exists: bool,
    pub version: i64,
    pub benefits: Vec<SnapshotBenefit>,
}

/// One page of Polar's changes: snapshots and grants past a cursor.
#[derive(Clone, Debug, Deserialize)]
pub(crate) struct Changes {
    pub changes: Vec<Snapshot>,
    #[serde(default)]
    pub grants: Vec<GrantsSnapshot>,
    pub cursor: String,
    pub has_more: bool,
    /// Changes were missed: every snapshot may be stale.
    pub reset: bool,
    pub configuration_changed: bool,
    /// Seconds.
    pub next_poll_in: f64,
}

/// A customer's metered balance, as Outpost reads it.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CustomerMeter {
    pub meter_id: String,
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub consumed_units: JsonNumber,
    pub credited_units: JsonNumber,
    pub balance: JsonNumber,
}

/// The benefit the customer holds, with its metadata.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct GrantedBenefit {
    pub id: String,
    pub external_id: Option<String>,
    pub metadata: Map<String, JsonValue>,
}

/// Which meter a read balances: exactly one of the meter identifiers.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct MeterQuery {
    pub meter_id: Option<String>,
    pub external_meter_id: Option<String>,
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
}

/// Which grant a benefit check looks for: exactly one of the benefit
/// identifiers, at most one of the member identifiers.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct BenefitQuery {
    pub customer_id: Option<String>,
    pub external_customer_id: Option<String>,
    pub member_id: Option<String>,
    pub external_member_id: Option<String>,
    pub benefit_id: Option<String>,
    pub external_benefit_id: Option<String>,
}

/// The outcome of a grants check: the benefit held, none, or an unknown
/// customer.
#[derive(Clone, Debug, PartialEq)]
enum Held {
    Benefit(String),
    None,
    UnknownCustomer,
}

/// What a snapshot asked Polar about its sealed pending events.
#[derive(Clone, Debug)]
struct Confirmation {
    snapshot: Snapshot,
    confirmed: BTreeMap<i64, Vec<String>>,
}

/// An event waiters can await until it is set. Plays upstream's
/// `anyio.Event`.
#[derive(Debug)]
struct FetchEvent {
    set: watch::Sender<bool>,
}

impl FetchEvent {
    fn new() -> Self {
        let (set, _) = watch::channel(false);
        Self { set }
    }

    fn trigger(&self) {
        let _ = self.set.send(true);
    }

    async fn wait(&self) {
        let mut receiver = self.set.subscribe();
        let _ = receiver.wait_for(|set| *set).await;
    }
}

/// One shared look at the fleet's fetch count, `POLL_INTERVAL` apart. The
/// count rides the signal, as upstream's shared promise carries it to
/// every awaiter: no second cell to guard.
#[derive(Debug)]
struct FetchedPoll {
    done: watch::Sender<Option<Option<String>>>,
}

impl FetchedPoll {
    async fn wait(&self) -> Option<Option<String>> {
        let mut receiver = self.done.subscribe();
        // A channel closed before its reply, as when the instance stopped
        // mid-poll, counts as no reply.
        let _ = receiver.wait_for(Option::is_some).await;
        (*receiver.borrow()).clone()
    }

    fn finish(&self, count: Option<Option<String>>) {
        let _ = self.done.send(count);
    }
}

/// A Redis lock's renewal: extends it while its holder still owns it.
struct LockRenewer<S> {
    shared: Arc<Shared<S>>,
    key: String,
    token: String,
    ttl: u64,
}

/// Extends a lock at most once per quarter of its time to live: it stays
/// held, and a page of snapshots does not cost a command each. The last
/// extension is one atomic — the check and the mark are a single
/// compare-and-swap, as upstream's synchronous closure is atomic by the
/// event loop — so a lost racer sees the winner's fresh mark and skips,
/// with no lock and nothing to poison.
struct ThrottledRenewer<S> {
    inner: Arc<LockRenewer<S>>,
    /// Milliseconds since `anchor` of the last extension; zero before the
    /// first. Relaxed ordering suffices: nothing is published through the
    /// mark beyond the decision itself.
    extended: AtomicU64,
    anchor: Instant,
    ttl: Duration,
}

/// Where a configuration comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ConfigureSource {
    /// The organization's copy in Redis: each token reloads it once the
    /// pull hash says the configuration changed.
    Redis,
    /// Polar, storing both copies.
    Polar,
    /// The shared identity key, or Polar when Redis holds none.
    Either,
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is past the epoch")
        .as_millis()
        .try_into()
        .expect("milliseconds since the epoch fit an i64")
}

/// A millisecond timestamp or interval as Redis stores it: the wire format
/// of the fleet's clock, parsed whole.
fn millis(value: &str) -> Option<i64> {
    value.parse::<i64>().ok()
}

fn json_number(value: f64) -> JsonNumber {
    if value.is_finite() && value.fract() == 0.0 && value.abs() < 9.007_199_254_740_992e15 {
        JsonNumber::from(value as i64)
    } else {
        JsonNumber::from_f64(value).unwrap_or_else(|| JsonNumber::from(0))
    }
}

fn opt_string(value: &RedisValue) -> Option<String> {
    match value {
        RedisValue::BulkString(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
        RedisValue::SimpleString(text) => Some(text.clone()),
        _ => None,
    }
}

fn opt_i64(value: &RedisValue) -> Option<i64> {
    match value {
        RedisValue::Int(int) => Some(*int),
        other => opt_string(other).and_then(|text| text.parse().ok()),
    }
}

fn array(value: RedisValue) -> Vec<RedisValue> {
    match value {
        RedisValue::Array(items) => items,
        RedisValue::Nil => Vec::new(),
        other => vec![other],
    }
}

fn retry_after(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|delay| *delay >= 0.0)
}

fn customer_arguments(customer: &str) -> JsonValue {
    let (kind, identifier) = customer.split_once(':').expect("customer keys carry a kind");
    match kind {
        "customer" => json!({ "customer_id": identifier }),
        _ => json!({ "external_customer_id": identifier }),
    }
}

fn percent_encode_query(value: &str) -> String {
    const QUERY: &percent_encoding::AsciiSet =
        &percent_encoding::NON_ALPHANUMERIC.remove(b'-').remove(b'_').remove(b'.').remove(b'~');
    percent_encoding::utf8_percent_encode(value, QUERY).to_string()
}

fn is_client_error(status: u16) -> bool {
    (400..500).contains(&status)
}

/// The plumbing every Outpost HTTP route rides: a caller-supplied Tower
/// transport, the endpoint, the credential, and the default request
/// deadline. Requests carry the headers the generated Polar clients send,
/// including the `Polar-Version` Outpost names — [`POLAR_VERSION`] unless
/// the builder overrode it.
struct PolarEndpoint<S> {
    service: S,
    base_url: Url,
    authorization: Option<http::HeaderValue>,
    polar_version: String,
    timeout: Duration,
}

impl<S> PolarEndpoint<S> {
    /// Build a request: relative paths join with the base URL's path as a
    /// directory, JSON bodies carry the content type, and Outpost names its
    /// API version.
    fn build(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
    ) -> Result<http::Request<RequestBody>, OutpostError> {
        let mut base_url = self.base_url.clone();
        if !base_url.path().ends_with('/') {
            base_url.set_path(&format!("{}/", base_url.path()));
        }
        let base_url =
            base_url.join("./").map_err(|error| OutpostError::BuildRequest(error.to_string()))?;
        let mut request = http::Request::builder()
            .uri(format!("{base_url}{path}").as_str())
            .method(method)
            .header("Accept", "application/json")
            .header("Polar-Version", self.polar_version.as_str());
        if let Some(authorization) = &self.authorization {
            request = request.header(http::header::AUTHORIZATION, authorization.clone());
        }
        if body.is_some() {
            request = request.header(http::header::CONTENT_TYPE, "application/json");
        }
        request
            .body(RequestBody::new(body.map(bytes::Bytes::from).unwrap_or_default()))
            .map_err(|error| OutpostError::BuildRequest(error.to_string()))
    }
}

impl<S, B> PolarEndpoint<S>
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
    /// One request through the transport, decoding the answer. The lost link
    /// plays upstream's transport errors; a refused credential stops the
    /// instance.
    async fn request<T: serde::de::DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
        timeout: Option<Duration>,
    ) -> Result<T, OutpostError> {
        let request = self.build(method, path, body)?;
        let deadline = timeout.unwrap_or(self.timeout);
        let future = async {
            let response = self
                .service
                .clone()
                .oneshot(request)
                .await
                .map_err(|error| OutpostError::Http(error.to_string()))?;
            let status = response.status();
            let retry_after = response
                .headers()
                .get("Retry-After")
                .and_then(|value| value.to_str().ok())
                .and_then(retry_after);
            let body = response
                .into_body()
                .collect()
                .await
                .map_err(|error| OutpostError::Http(error.to_string()))?
                .to_bytes();
            if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
                return Err(OutpostError::Refused);
            }
            if !status.is_success() {
                return Err(OutpostError::Status { status: status.as_u16(), retry_after });
            }
            serde_json::from_slice(&body)
                .map_err(|error| OutpostError::DecodeResponse(error.to_string()))
        };
        tokio::time::timeout(deadline, future).await.map_err(|_| OutpostError::Timeout)?
    }
}

/// The configuration this instance serves, swapped whole so every reader
/// sees one consistent copy: the reducers with their compiled matchers,
/// the benefits, and the key prefix they are stored under.
struct ConfigState {
    prefix: String,
    reducers: Vec<Reducer>,
    matchers: Vec<ReducerMatcher>,
    benefits: HashMap<String, ConfigurationBenefit>,
}

impl ConfigState {
    fn new() -> Self {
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
struct FleetState {
    failure: Option<OutpostError>,
    /// Milliseconds since the epoch.
    failed_at: i64,
    pulled_at: i64,
    /// Milliseconds between pulls.
    pull_interval: i64,
    /// Milliseconds since the epoch before the fleet pulls again; zero
    /// holds nobody back.
    pull_retry_at: i64,
    resets: Option<i64>,
    configuration_revision: Option<i64>,
}

impl FleetState {
    fn new() -> Self {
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

    /// Records a pull at `at` (milliseconds since the epoch): a pull that
    /// succeeded since the failure, on this instance or another, ends it.
    fn pulled(&mut self, at: i64) {
        self.pulled_at = at;
        if self.failure.is_some() && at > self.failed_at {
            self.failure = None;
        }
    }
}

/// A lock of one of the leaf cells (`queued`, `tasks`), recovered from a
/// poison: the segments that hold them are infallible, so the data is
/// sound even where a panic elsewhere left the lock poisoned.
fn leaf<T>(result: std::sync::LockResult<T>) -> T {
    result.unwrap_or_else(|error| error.into_inner())
}

/// The client state every background task shares. The two mutable groups
/// are read-mostly snapshot cells ([`ArcSwap`]): reads never queue behind
/// anything, writes are whole-snapshot swaps, and nothing can be poisoned.
/// The single-flight cells keep their async mutexes, as upstream's events
/// and promise dedups; the leaf mutexes hold infallible segments, so a
/// poisoned one recovers its data instead of cascading.
struct Shared<S> {
    endpoint: PolarEndpoint<S>,
    redis: redis::Client,
    conn: AsyncRwLock<Option<MultiplexedConnection>>,
    running: AtomicBool,
    redis_available: AtomicBool,
    configured: AtomicBool,
    configuration: ArcSwap<ConfigState>,
    fleet: ArcSwap<FleetState>,
    configuration_key: String,
    applying: AsyncMutex<()>,
    queued: Mutex<Vec<String>>,
    requesting: AsyncMutex<HashMap<String, Arc<FetchEvent>>>,
    pulling: AsyncMutex<Option<Arc<FetchEvent>>>,
    fetched_poll: AsyncMutex<Option<Arc<FetchedPoll>>>,
    shutdown: AsyncMutex<Option<watch::Sender<bool>>>,
    tasks: Mutex<Vec<JoinHandle<()>>>,
    snapshot_timeout: Duration,
    confirm_timeout: Duration,
}

impl<S> Shared<S> {
    fn new(endpoint: PolarEndpoint<S>, redis: redis::Client) -> Result<Self, OutpostError> {
        // Share configuration across instances using the same token: the
        // identity is what they send for the configuration, hashed as
        // upstream hashes it.
        let probe = endpoint.build(Method::GET, "v1/outpost/configuration", None)?;
        let identity = serde_json::to_vec(&serde_json::json!([
            probe.uri().to_string(),
            probe.headers().get(http::header::AUTHORIZATION).and_then(|value| value.to_str().ok()),
            probe.headers().get("Polar-Organization").and_then(|value| value.to_str().ok()),
        ]))
        .map_err(|error| OutpostError::BuildRequest(error.to_string()))?;
        let identity = super::reducer::hex(&Sha256::digest(&identity));
        Ok(Self {
            endpoint,
            redis,
            conn: AsyncRwLock::new(None),
            running: AtomicBool::new(false),
            redis_available: AtomicBool::new(false),
            configured: AtomicBool::new(false),
            configuration: ArcSwap::from_pointee(ConfigState::new()),
            fleet: ArcSwap::from_pointee(FleetState::new()),
            configuration_key: format!("{KEY_VERSION}:configuration:{identity}"),
            applying: AsyncMutex::new(()),
            queued: Mutex::new(Vec::new()),
            requesting: AsyncMutex::new(HashMap::new()),
            pulling: AsyncMutex::new(None),
            fetched_poll: AsyncMutex::new(None),
            shutdown: AsyncMutex::new(None),
            tasks: Mutex::new(Vec::new()),
            snapshot_timeout: Duration::from_secs(SNAPSHOT_TIMEOUT),
            confirm_timeout: Duration::from_secs(CONFIRM_TIMEOUT),
        })
    }

    fn prefix(&self) -> String {
        self.configuration.load().prefix.clone()
    }

    fn pull_key(&self) -> String {
        format!("{}:pull", self.prefix())
    }

    fn cold_key(&self) -> String {
        format!("{}:cold", self.prefix())
    }

    fn cold_lock_key(&self) -> String {
        format!("{}:cold:lock", self.prefix())
    }

    fn pull_lock_key(&self) -> String {
        format!("{}:pull:lock", self.prefix())
    }

    fn missing_key(&self, identity: &str) -> String {
        format!("{}:missing:{identity}", self.prefix())
    }

    fn fetch_key(&self, identity: &str) -> String {
        format!("{}:fetch:{identity}", self.prefix())
    }

    fn reducers(&self) -> Vec<Reducer> {
        self.configuration.load().reducers.clone()
    }

    fn resets(&self) -> Option<i64> {
        self.fleet.load().resets
    }

    fn set_resets(&self, resets: Option<i64>) {
        self.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.resets = resets;
            Arc::new(next)
        });
    }

    fn configuration_revision(&self) -> Option<i64> {
        self.fleet.load().configuration_revision
    }

    fn connected(&self) -> bool {
        self.fleet.load().failure.is_none()
            && self.redis_available.load(Ordering::SeqCst)
            && self.configured.load(Ordering::SeqCst)
    }

    /// Whether close signalled: a loop that reads this leaves at its next
    /// boundary, releasing the lock it holds, as upstream's cancelled tasks
    /// unwind through their finally blocks.
    async fn shutting_down(&self) -> bool {
        self.shutdown.lock().await.as_ref().is_some_and(|sender| *sender.borrow())
    }

    fn fail(&self, error: OutpostError) {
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

    fn fail_unless_transient(&self, error: OutpostError) {
        if !error.is_transient() {
            self.fail(error);
        }
    }

    fn spawn_task<F>(&self, future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        let handle = tokio::spawn(future);
        let mut tasks = leaf(self.tasks.lock());
        tasks.retain(|handle| !handle.is_finished());
        tasks.push(handle);
    }
}

/// The Outpost client. Construct one with [`Outpost::builder`] and
/// [`OutpostBuilder::build_with`], then [`Outpost::start`] before tracking
/// or reading, and [`Outpost::close`] when done.
pub struct Outpost<S> {
    shared: Arc<Shared<S>>,
}

/// Configure the credential, endpoint, and request deadline before supplying
/// a transport, mirroring the generated client's builder.
///
/// Defaults to production with a five-second request timeout. An explicit
/// base URL takes precedence.
pub struct OutpostBuilder {
    access_token: Option<AccessToken>,
    base_url: Url,
    polar_version: String,
    timeout: Duration,
}

impl OutpostBuilder {
    /// Start with production and a five-second timeout. Pass `None` for no
    /// authentication.
    pub fn new(access_token: impl Into<Option<AccessToken>>) -> Self {
        Self {
            access_token: access_token.into(),
            // Production, as the 2026-10 API version's default environment.
            base_url: Url::parse("https://api.polar.sh").expect("the production URL parses"),
            polar_version: POLAR_VERSION.to_owned(),
            timeout: Duration::from_secs(5),
        }
    }

    /// Override the endpoint, including any subsequent changes.
    pub fn base_url(mut self, base_url: Url) -> Self {
        self.base_url = base_url;
        self
    }

    /// Override the API version Outpost names in its requests'
    /// `Polar-Version` header. The default is [`POLAR_VERSION`]; a fleet
    /// running another version matches its generated client's header.
    pub fn polar_version(mut self, version: impl Into<String>) -> Self {
        self.polar_version = version.into();
        self
    }

    /// Set the default request deadline. The confirm route has its own
    /// shorter one.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Build a client over a caller-supplied Tower transport and a Redis
    /// URL. Construction places no service bounds on `S`; starting requires
    /// a cloneable service accepting
    /// [`http::Request<RequestBody>`](super::RequestBody).
    ///
    /// # Errors
    /// Returns an error if the Redis URL is malformed or the configuration
    /// request cannot form.
    pub fn build_with<S>(self, transport: S, redis_url: &str) -> Result<Outpost<S>, OutpostError> {
        let authorization = self
            .access_token
            .as_ref()
            .map(AccessToken::to_header)
            .transpose()
            .map_err(|error| OutpostError::BuildRequest(error.to_string()))?;
        let endpoint = PolarEndpoint {
            service: transport,
            base_url: self.base_url,
            authorization,
            polar_version: self.polar_version,
            timeout: self.timeout,
        };
        let redis = redis::Client::open(redis_url)
            .map_err(|error| OutpostError::Redis(error.to_string()))?;
        Ok(Outpost { shared: Arc::new(Shared::new(endpoint, redis)?) })
    }
}

impl Outpost<()> {
    /// Create a builder with production and a five-second timeout. Pass
    /// `None` for no authentication.
    pub fn builder(access_token: impl Into<Option<AccessToken>>) -> OutpostBuilder {
        OutpostBuilder::new(access_token)
    }
}

impl<S, B> Outpost<S>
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
    /// Connect to Redis, load the configuration, and start the background
    /// pull. Plays upstream's `__aenter__`.
    ///
    /// # Errors
    /// Returns an error if Redis does not answer in time, Polar refuses the
    /// configuration, or the pull hash cannot be read.
    pub async fn start(&mut self) -> Result<(), OutpostError> {
        match self.start_inner().await {
            Ok(()) => Ok(()),
            Err(error) => {
                self.teardown().await;
                Err(match error {
                    OutpostError::RedisLost => OutpostError::RedisUnavailable,
                    other => other,
                })
            }
        }
    }

    async fn start_inner(&mut self) -> Result<(), OutpostError> {
        let shared = self.shared.clone();
        if shared.running.load(Ordering::SeqCst) {
            return Err(OutpostError::AlreadyConnected);
        }
        shared.configured.store(false, Ordering::SeqCst);
        shared.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.pull_retry_at = 0;
            next.configuration_revision = None;
            next.resets = None;
            next.failure = None;
            Arc::new(next)
        });
        let connection = shared.connect_redis().await?;
        *shared.conn.write().await = Some(connection);
        shared.redis_available.store(true, Ordering::SeqCst);
        shared.running.store(true, Ordering::SeqCst);
        let result = async {
            shared.configure(ConfigureSource::Either).await?;
            // The scripts wait cached on the server: every later call is one
            // EVALSHA.
            shared.prewarm_scripts().await?;
            shared.load_pull().await?;
            let (shutdown, receiver) = watch::channel(false);
            *shared.shutdown.lock().await = Some(shutdown);
            let puller = shared.clone();
            shared.spawn_task(async move {
                pull_on_time(puller, receiver).await;
            });
            Ok(())
        }
        .await;
        if result.is_err() {
            // The failed start leaves nothing behind: a fresh one rebuilds
            // from the configuration.
            shared.redis_available.store(false, Ordering::SeqCst);
            shared.running.store(false, Ordering::SeqCst);
            *shared.conn.write().await = None;
        }
        result
    }

    /// Stop the background pull and close the Redis connection after the
    /// in-flight work ends, at most thirty seconds. Plays upstream's
    /// `__aexit__`; safe to call more than once.
    pub async fn close(&mut self) {
        self.teardown().await;
    }

    async fn teardown(&self) {
        let shared = self.shared.clone();
        let _ = tokio::time::timeout(Duration::from_secs(30), async {
            if let Some(pulling) = shared.pulling.lock().await.clone() {
                pulling.wait().await;
            }
            let fetching: Vec<Arc<FetchEvent>> =
                shared.requesting.lock().await.values().cloned().collect();
            for event in fetching {
                event.wait().await;
            }
            let _applying = shared.applying.lock().await;
        })
        .await;
        // Signal first, as upstream cancels its task group: every loop
        // leaves at its next boundary, releasing the locks it holds on the
        // way out. The sender stays: the loops read it while they unwind.
        if let Some(shutdown) = shared.shutdown.lock().await.as_ref() {
            let _ = shutdown.send(true);
        }
        // Join the unwinding, bounded: the loops exit on their own and the
        // join returns promptly. Anything still stuck past the ceiling is
        // the safety net, as upstream's prompt cancellation makes its
        // aclose return without one.
        let mut tasks: Vec<JoinHandle<()>> = leaf(shared.tasks.lock()).drain(..).collect();
        let _ = tokio::time::timeout(Duration::from_secs(30), async {
            for task in tasks.iter_mut() {
                let _ = task.await;
            }
        })
        .await;
        for task in tasks {
            task.abort();
        }
        let _ = shared.shutdown.lock().await.take();
        *shared.conn.write().await = None;
        shared.redis_available.store(false, Ordering::SeqCst);
        shared.running.store(false, Ordering::SeqCst);
        shared.configured.store(false, Ordering::SeqCst);
        shared.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.failure = None;
            Arc::new(next)
        });
        shared.configuration.store(Arc::new(ConfigState::new()));
        shared.requesting.lock().await.clear();
        *shared.pulling.lock().await = None;
        *shared.fetched_poll.lock().await = None;
        leaf(shared.queued.lock()).clear();
    }

    /// Whether the instance serves: configured, with Redis answering and no
    /// failure standing.
    pub fn connected(&self) -> bool {
        self.shared.connected()
    }

    /// Record one event, reduced locally. Reject an event Outpost cannot
    /// reconcile with Polar.
    ///
    /// # Errors
    /// Returns an error when the event carries no `external_id`, identifies
    /// its customer ambiguously, or Redis is unavailable.
    pub async fn track(&self, event: EventInput) -> Result<(), OutpostError> {
        guard(self.shared.track(event).await)
    }

    /// Read a customer's metered balance from Redis and Polar's snapshots.
    /// `None` when Polar does not know the customer.
    ///
    /// # Errors
    /// Returns an error for an ambiguous query, an unknown meter, a
    /// snapshot that does not arrive in time, or an unavailable Redis.
    pub async fn meter(&self, query: MeterQuery) -> Result<Option<CustomerMeter>, OutpostError> {
        guard(self.shared.meter(&query).await)
    }

    /// The customer's readiness alone: waits for the first snapshot of
    /// every reducer like a read does.
    ///
    /// # Errors
    /// Returns an error for an ambiguous customer or an unavailable Redis.
    pub async fn actor(
        &self,
        customer_id: Option<String>,
        external_customer_id: Option<String>,
    ) -> Result<(), OutpostError> {
        guard(self.shared.actor(customer_id.as_deref(), external_customer_id.as_deref()).await)
    }

    /// The benefit the customer holds, with its metadata, or `None`. With a
    /// member, a grant to that member or to the customer counts.
    ///
    /// # Errors
    /// Returns an error for an ambiguous query, a grants snapshot that does
    /// not arrive in time, or an unavailable Redis.
    pub async fn benefit(
        &self,
        query: BenefitQuery,
    ) -> Result<Option<GrantedBenefit>, OutpostError> {
        guard(self.shared.benefit(&query).await)
    }
}

/// The lost link plays upstream's `UnavailableRedisError` once it reaches a
/// merchant call.
fn guard<T>(result: Result<T, OutpostError>) -> Result<T, OutpostError> {
    match result {
        Err(OutpostError::RedisLost) => Err(OutpostError::RedisUnavailable),
        other => other,
    }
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
    async fn connect_redis(&self) -> Result<MultiplexedConnection, OutpostError> {
        let deadline = Instant::now() + Duration::from_secs(TIMEOUT);
        let mut failures = 0u32;
        loop {
            // A connection the server closes at once, as under a burst of
            // new ones, is tried again until the timeout.
            let failure = match self.redis.get_multiplexed_async_connection().await {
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

    async fn connection(&self) -> Result<MultiplexedConnection, OutpostError> {
        self.conn.read().await.clone().ok_or(OutpostError::NotRunning)
    }

    /// What the merchant calls fails while the instance is stopped. The
    /// pull goes on behind it, at its backoff: one that succeeds ends the
    /// failure.
    async fn require_running(self: &Arc<Self>) -> Result<(), OutpostError> {
        if let Some(failure) = self.fleet.load().failure.clone() {
            self.refresh_quietly();
            return Err(failure);
        }
        self.require_redis().await
    }

    async fn require_redis(&self) -> Result<(), OutpostError> {
        if !self.running.load(Ordering::SeqCst) {
            return Err(OutpostError::NotRunning);
        }
        // Fail fast during an outage: the reconnect says when Redis answers
        // again.
        if !self.redis_available.load(Ordering::SeqCst) {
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
        if !self.redis_available.load(Ordering::SeqCst) || !self.running.load(Ordering::SeqCst) {
            return;
        }
        self.redis_available.store(false, Ordering::SeqCst);
        let shared = self.clone();
        self.spawn_task(async move {
            reconnect(shared).await;
        });
    }

    /// Runs a Redis command's result, ending the link on a lost connection.
    async fn check_redis<T>(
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

    async fn get(self: &Arc<Self>, key: &str) -> Result<Option<String>, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("GET").arg(key).query_async::<RedisValue>(&mut connection).await;
        Ok(opt_string(&self.check_redis(result).await?))
    }

    async fn set(self: &Arc<Self>, key: &str, value: &str) -> Result<(), OutpostError> {
        let mut connection = self.connection().await?;
        let result =
            redis::cmd("SET").arg(key).arg(value).query_async::<RedisValue>(&mut connection).await;
        self.check_redis(result).await.map(|_| ())
    }

    async fn exists(self: &Arc<Self>, key: &str) -> Result<i64, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("EXISTS").arg(key).query_async::<i64>(&mut connection).await;
        self.check_redis(result).await
    }

    async fn delete(self: &Arc<Self>, key: &str) -> Result<i64, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("DEL").arg(key).query_async::<i64>(&mut connection).await;
        self.check_redis(result).await
    }

    async fn hget(
        self: &Arc<Self>,
        key: &str,
        field: &str,
    ) -> Result<Option<String>, OutpostError> {
        let mut connection = self.connection().await?;
        let result =
            redis::cmd("HGET").arg(key).arg(field).query_async::<RedisValue>(&mut connection).await;
        Ok(opt_string(&self.check_redis(result).await?))
    }

    async fn hkeys(self: &Arc<Self>, key: &str) -> Result<Vec<String>, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("HKEYS").arg(key).query_async::<RedisValue>(&mut connection).await;
        Ok(array(self.check_redis(result).await?).iter().filter_map(opt_string).collect())
    }

    async fn hmget(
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

    async fn hincrby(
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

    async fn card(self: &Arc<Self>, key: &str) -> Result<i64, OutpostError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("SCARD").arg(key).query_async::<i64>(&mut connection).await;
        self.check_redis(result).await
    }

    /// Calls a cached Redis script, running it whole once the server does
    /// not hold it cached.
    async fn call_script(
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

    async fn eval_script(
        self: &Arc<Self>,
        script: &LuaScript,
        keys: &[String],
        args: &[String],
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
    async fn prewarm_scripts(self: &Arc<Self>) -> Result<(), OutpostError> {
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
    async fn take_lock(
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

    async fn extend_lock(
        self: &Arc<Self>,
        key: &str,
        token: &str,
        ttl: u64,
    ) -> Result<bool, OutpostError> {
        let args = vec![token.to_owned(), (ttl * 1000).to_string()];
        let result = self.call_script(&EXTEND_LOCK, &[key.to_owned()], &args).await?;
        Ok(opt_i64(&result).unwrap_or(0) != 0)
    }

    async fn release_lock(self: &Arc<Self>, key: &str, token: &str) -> Result<bool, OutpostError> {
        let result =
            self.call_script(&RELEASE_LOCK, &[key.to_owned()], &[token.to_owned()]).await?;
        Ok(opt_i64(&result).unwrap_or(0) != 0)
    }

    /// One more failure on the key, for the whole fleet: when to try again,
    /// in milliseconds since the epoch, as the backoff script stores it. A
    /// Redis that does not answer counts the failure locally.
    async fn back_off(
        self: &Arc<Self>,
        key: &str,
        forget_after: Option<i64>,
        first: u64,
        maximum: u64,
    ) -> i64 {
        let local = now_ms() + (first * 1000) as i64;
        if !self.running.load(Ordering::SeqCst) {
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
    async fn request<T: serde::de::DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
        timeout: Option<Duration>,
    ) -> Result<T, OutpostError> {
        self.endpoint.request(method, path, body, timeout).await
    }

    async fn configure(self: &Arc<Self>, source: ConfigureSource) -> Result<bool, OutpostError> {
        self.require_redis().await?;
        let key = match source {
            ConfigureSource::Redis => format!("{}:configuration", self.prefix()),
            _ => self.configuration_key.clone(),
        };
        let stored = if source == ConfigureSource::Polar { None } else { self.get(&key).await? };
        if stored.is_none() && source == ConfigureSource::Redis {
            return Ok(false);
        }
        let configuration = match stored {
            Some(text) => serde_json::from_str(&text)
                .map_err(|error| OutpostError::DecodeResponse(error.to_string()))?,
            None => {
                let configuration: Configuration =
                    self.request(Method::GET, "v1/outpost/configuration", None, None).await?;
                let dumped = serde_json::to_string(&configuration)
                    .map_err(|error| OutpostError::DecodeResponse(error.to_string()))?;
                self.set(&self.configuration_key, &dumped).await?;
                // Only the pull writes the organization's copy: a fetch at
                // start may be older than it.
                if source == ConfigureSource::Polar {
                    let key =
                        format!("{KEY_VERSION}:{}:configuration", configuration.organization_id);
                    self.set(&key, &dumped).await?;
                }
                configuration
            }
        };
        let prefix = format!("{KEY_VERSION}:{}", configuration.organization_id);
        let reducers: Vec<Reducer> = configuration
            .reducers
            .iter()
            .filter(|reducer| super::reducer::is_reducible(reducer))
            .cloned()
            .collect();
        let matchers = with_matchers(&reducers);
        let benefits: HashMap<String, ConfigurationBenefit> = configuration
            .benefits
            .iter()
            .map(|benefit| (benefit.id.clone(), benefit.clone()))
            .collect();
        // One swap, so every reader sees the reducers, their matchers, the
        // benefits, and the prefix of one configuration together.
        self.configuration.store(Arc::new(ConfigState { prefix, reducers, matchers, benefits }));
        self.configured.store(true, Ordering::SeqCst);
        Ok(true)
    }

    fn find_reducer(&self, kind: ReducerKind, meter_id: &str) -> Option<Reducer> {
        self.reducers().into_iter().find(|reducer| {
            reducer.kind == kind && reducer.meters.iter().any(|meter| meter.id == meter_id)
        })
    }

    /// The meter its ID names, or every version sharing its external ID,
    /// with its usage and credit reducers.
    fn find_versions(
        &self,
        meter_id: Option<&str>,
        external_meter_id: Option<&str>,
    ) -> Vec<(ReducerMeter, Reducer, Option<Reducer>)> {
        let mut versions = Vec::new();
        for usage in self.reducers() {
            if usage.kind != ReducerKind::Usage {
                continue;
            }
            for meter in &usage.meters {
                let named = match meter_id {
                    Some(meter_id) => meter.id == meter_id,
                    None => meter.external_id.as_deref() == external_meter_id,
                };
                if named {
                    versions.push((
                        meter.clone(),
                        usage.clone(),
                        self.find_reducer(ReducerKind::Credit, &meter.id),
                    ));
                }
            }
        }
        versions
    }

    fn validate(event: &EventInput) -> Result<(), OutpostError> {
        match event.external_id.as_deref() {
            Some(external_id) if !external_id.is_empty() => Ok(()),
            _ => Err(OutpostError::MissingExternalId),
        }
    }

    async fn track(self: &Arc<Self>, event: EventInput) -> Result<(), OutpostError> {
        self.require_running().await?;
        Self::validate(&event)?;
        let parsed = event.parse()?;
        let bucket_start = get_bucket_start(&parsed.timestamp);
        let configuration = self.configuration.load_full();
        let matches = match_event(&configuration.matchers, &parsed)?;
        if matches.is_empty() {
            return Ok(());
        }
        let external_id = event.external_id.clone().expect("validated events carry an external_id");
        for (reducer_id, value) in matches {
            let identity = format!("{}:{reducer_id}", parsed.external_customer_id);
            // Every write is one atomic script: several writes apply in any
            // order, their increments commute.
            let keys = vec![
                format!("{}:state:{identity}", self.prefix()),
                format!("{}:pending:{identity}:{bucket_start}", self.prefix()),
                format!("{}:settled:{identity}:{bucket_start}", self.prefix()),
            ];
            let args = vec![bucket_start.to_string(), value.to_arg(), external_id.clone()];
            self.call_script(&WRITE_BUCKET, &keys, &args).await?;
        }
        Ok(())
    }

    async fn meter(
        self: &Arc<Self>,
        query: &MeterQuery,
    ) -> Result<Option<CustomerMeter>, OutpostError> {
        let customer =
            customer_key(query.customer_id.as_deref(), query.external_customer_id.as_deref())?;
        if query.meter_id.is_none() == query.external_meter_id.is_none() {
            return Err(OutpostError::AmbiguousMeter);
        }
        self.require_running().await?;
        self.refresh().await?;
        let versions =
            self.find_versions(query.meter_id.as_deref(), query.external_meter_id.as_deref());
        if versions.is_empty() {
            return Err(OutpostError::UnknownMeter(
                query
                    .meter_id
                    .clone()
                    .or_else(|| query.external_meter_id.clone())
                    .unwrap_or_default(),
            ));
        }
        let mut reducers: Vec<Reducer> = Vec::new();
        for (_, usage, credit) in &versions {
            reducers.push(usage.clone());
            if let Some(credit) = credit {
                reducers.push(credit.clone());
            }
        }
        let statistics: Vec<String> = reducers.iter().map(statistics_of).collect();
        let states = self.read(&customer, &reducers, &statistics).await?;
        if states.iter().any(Option::is_none) {
            return Ok(None);
        }
        let mut by_reducer: HashMap<String, &ReducerState> = HashMap::new();
        for (reducer, state) in reducers.iter().zip(&states) {
            if let Some(state) = state {
                by_reducer.insert(reducer.id.clone(), state);
            }
        }
        // A balance without its credits would read as overdrawn.
        if by_reducer.values().any(|state| state.cold_until.is_none()) {
            return Err(OutpostError::NotReady);
        }
        let billed: Vec<&(ReducerMeter, Reducer, Option<Reducer>)> = versions
            .iter()
            .filter(|(_, usage, _)| by_reducer.get(&usage.id).is_some_and(|state| state.is_billed))
            .collect();
        // A customer moving to another version can be billed on both until
        // Polar's snapshots of the move all arrive: the current version
        // wins. Billed on none: the current one too.
        let candidates: Vec<&(ReducerMeter, Reducer, Option<Reducer>)> =
            if billed.is_empty() { versions.iter().collect() } else { billed };
        let (meter, usage, credit) = candidates
            .first()
            .map(|version| {
                candidates.iter().find(|(meter, ..)| meter.is_current).unwrap_or(version)
            })
            .cloned()
            .expect("the versions are not empty");
        let consumed = consumed_units(by_reducer[&usage.id], usage.aggregation.func())?;
        let credited = credit
            .as_ref()
            .map(|credit| consumed_units(by_reducer[&credit.id], credit.aggregation.func()))
            .transpose()?
            .unwrap_or(0.0);
        Ok(Some(CustomerMeter {
            meter_id: meter.id.clone(),
            customer_id: query.customer_id.clone(),
            external_customer_id: query.external_customer_id.clone(),
            consumed_units: json_number(consumed),
            credited_units: json_number(credited),
            balance: json_number(credited - consumed),
        }))
    }

    /// The customer's readiness alone, for every reducer.
    async fn actor(
        self: &Arc<Self>,
        customer_id: Option<&str>,
        external_customer_id: Option<&str>,
    ) -> Result<(), OutpostError> {
        let customer = customer_key(customer_id, external_customer_id)?;
        self.require_running().await?;
        self.refresh().await?;
        let reducers = self.reducers();
        let statistics = vec![String::new(); reducers.len()];
        self.read(&customer, &reducers, &statistics).await?;
        Ok(())
    }

    async fn benefit(
        self: &Arc<Self>,
        query: &BenefitQuery,
    ) -> Result<Option<GrantedBenefit>, OutpostError> {
        let customer =
            customer_key(query.customer_id.as_deref(), query.external_customer_id.as_deref())?;
        if query.benefit_id.is_none() == query.external_benefit_id.is_none() {
            return Err(OutpostError::AmbiguousBenefit);
        }
        if query.member_id.is_some() && query.external_member_id.is_some() {
            return Err(OutpostError::AmbiguousMember);
        }
        self.require_running().await?;
        self.refresh().await?;
        let base = match &query.benefit_id {
            Some(benefit_id) => format!("id:{benefit_id}"),
            None => format!(
                "external:{}",
                query.external_benefit_id.as_deref().expect("exactly one benefit identifier")
            ),
        };
        let mut fields = Vec::new();
        if let Some(member_id) = &query.member_id {
            fields.push(format!("{base}:"));
            fields.push(format!("{base}:m:{member_id}"));
        } else if let Some(external_member_id) = &query.external_member_id {
            fields.push(format!("{base}:"));
            fields.push(format!("{base}:x:{external_member_id}"));
        } else {
            fields.push(base);
        }
        let held = self.read_grants(&customer, &fields).await?;
        let Held::Benefit(held) = held else {
            return Ok(None);
        };
        // A benefit created since the configuration was read: its metadata
        // comes with the next one.
        let configuration = self.configuration.load_full();
        let benefit = configuration.benefits.get(&held).cloned().unwrap_or(ConfigurationBenefit {
            id: held.clone(),
            external_id: query.external_benefit_id.clone(),
            metadata: Map::new(),
        });
        Ok(Some(GrantedBenefit {
            id: benefit.id,
            external_id: benefit.external_id,
            metadata: benefit.metadata,
        }))
    }

    /// Reads the customer's states from Redis. One Polar has no snapshot of
    /// yet is asked for once, then read again each time the fleet ends a
    /// fetch.
    async fn read(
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
        if let Some(poll) = self.fetched_poll.lock().await.clone() {
            return Ok(poll.wait().await.flatten());
        }
        let (done, _) = watch::channel(None);
        let poll = Arc::new(FetchedPoll { done });
        *self.fetched_poll.lock().await = Some(poll.clone());
        let count = async {
            sleep(Duration::from_millis(POLL_INTERVAL)).await;
            shared.require_running().await?;
            shared.hget(&shared.pull_key(), "fetched").await
        }
        .await;
        let reported = count.clone().ok();
        let mut current = self.fetched_poll.lock().await;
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
    async fn read_grants(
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

    fn is_stale(&self, state: &Option<ReducerState>) -> bool {
        match state {
            Some(state) => state.confirmed_after_resets != self.resets(),
            None => false,
        }
    }

    /// Queues the identity once. The instance holding the cold lock asks
    /// Polar for the fleet's cold customers together and applies their
    /// states and grants.
    async fn fetch(self: &Arc<Self>, identity: &str) -> Arc<FetchEvent> {
        let mut requesting = self.requesting.lock().await;
        if let Some(fetching) = requesting.get(identity) {
            return fetching.clone();
        }
        let fetching = Arc::new(FetchEvent::new());
        requesting.insert(identity.to_owned(), fetching.clone());
        drop(requesting);
        let mut queued = leaf(self.queued.lock());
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
        let queued: Vec<String> = leaf(self.queued.lock()).drain(..).collect();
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
            if let Some(fetching) = self.requesting.lock().await.remove(identity) {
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
            let _applying = self.applying.lock().await;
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

    /// Starts the pull once due and no other instance pulled since. Waits
    /// for it, at most `snapshot_timeout`, once Redis may be stale, unless
    /// the last pull failed.
    async fn refresh(self: &Arc<Self>) -> Result<(), OutpostError> {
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

    async fn load_pull(self: &Arc<Self>) -> Result<(), OutpostError> {
        let fields = ["pulled_at", "next_poll_in", "retry_at", "configuration", "reset"];
        let values = self.hmget(&self.pull_key(), &fields).await?;
        let configured = values[3].as_deref().and_then(|text| text.parse::<i64>().ok());
        let revision = self.configuration_revision();
        // Another instance pulled a new configuration, maybe while this one
        // started. Redis holds it; once Redis lost it, the next read tries
        // again.
        if configured != revision && self.configure(ConfigureSource::Redis).await? {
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
        let mut pulling = self.pulling.lock().await;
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
        let result = self.pull_changes(wait).await;
        if let Err(error) = result {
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
        self.pulling.lock().await.take();
        done.trigger();
    }

    /// One instance of the fleet pulls at a time: the others learn the
    /// result through Redis.
    async fn pull_changes(self: &Arc<Self>, wait: bool) -> Result<(), OutpostError> {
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
                    self.configure(ConfigureSource::Polar).await?;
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
                    let _applying = self.applying.lock().await;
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

    /// Replaces the customer's grants with Polar's, unless pulled for a
    /// customer nobody here checks.
    async fn receive_grants(
        self: &Arc<Self>,
        snapshot: &GrantsSnapshot,
        pulled: bool,
        resets: Option<i64>,
    ) -> Result<bool, OutpostError> {
        if snapshot.customer_id.is_some() && snapshot.external_customer_id.is_some() {
            return Ok(false);
        }
        let customer = customer_key(
            snapshot.customer_id.as_deref(),
            snapshot.external_customer_id.as_deref(),
        )?;
        let key = format!("{}:grants:{customer}", self.prefix());
        let missing_key = self.missing_key(&format!("{customer}:grants"));
        if !snapshot.customer_exists {
            if pulled && self.exists(&key).await? == 0 {
                return Ok(false);
            }
            // The fleet asks again later, longer after each miss, and
            // forgets the misses past the longest wait.
            let _ = self
                .back_off(
                    &missing_key,
                    Some((2 * MAX_PULL_RETRY_DELAY * 1000) as i64),
                    PULL_RETRY_DELAY,
                    MAX_PULL_RETRY_DELAY,
                )
                .await;
            self.delete(&key).await?;
            return Ok(false);
        }
        // Each field holds the benefit it grants.
        let mut fields: Vec<String> = Vec::new();
        for benefit in &snapshot.benefits {
            let mut bases = vec![format!("id:{}", benefit.id)];
            if let Some(external_id) = &benefit.external_id {
                bases.push(format!("external:{external_id}"));
            }
            for base in &bases {
                fields.push(base.clone());
                fields.push(benefit.id.clone());
                if benefit.member_id.is_none() && benefit.external_member_id.is_none() {
                    fields.push(format!("{base}:"));
                    fields.push(benefit.id.clone());
                }
                if let Some(member_id) = &benefit.member_id {
                    fields.push(format!("{base}:m:{member_id}"));
                    fields.push(benefit.id.clone());
                }
                if let Some(external_member_id) = &benefit.external_member_id {
                    fields.push(format!("{base}:x:{external_member_id}"));
                    fields.push(benefit.id.clone());
                }
            }
        }
        let mut args = vec![
            if pulled { "1".to_owned() } else { String::new() },
            snapshot.version.to_string(),
            resets.map(|resets| resets.to_string()).unwrap_or_default(),
        ];
        args.extend(fields);
        let applied = self.call_script(&APPLY_GRANTS, &[key, missing_key], &args).await?;
        Ok(opt_i64(&applied).unwrap_or(0) == 1)
    }

    /// Applies Polar's snapshot, unless pulled for a customer nobody here
    /// reads. `resets` is the reset count when asked: after another reset,
    /// reads ask again.
    async fn receive_snapshot(
        self: &Arc<Self>,
        snapshot: &Snapshot,
        pulled: bool,
        resets: Option<i64>,
        renew: Option<&LockRenewer<S>>,
    ) -> Result<bool, OutpostError> {
        let reducers = self.reducers();
        if !reducers.iter().any(|reducer| reducer.id == snapshot.reducer_id) {
            return Ok(false);
        }
        if snapshot.customer_id.is_some() && snapshot.external_customer_id.is_some() {
            return Ok(false);
        }
        let customer = customer_key(
            snapshot.customer_id.as_deref(),
            snapshot.external_customer_id.as_deref(),
        )?;
        let identity = format!("{customer}:{}", snapshot.reducer_id);
        let key = format!("{}:state:{identity}", self.prefix());
        if !snapshot.customer_exists {
            // A pulled snapshot of a customer nobody here reads or writes
            // has no state in Redis.
            if pulled && self.exists(&key).await? == 0 {
                return Ok(false);
            }
            let _ = self
                .back_off(
                    &self.missing_key(&identity),
                    Some((2 * MAX_PULL_RETRY_DELAY * 1000) as i64),
                    PULL_RETRY_DELAY,
                    MAX_PULL_RETRY_DELAY,
                )
                .await;
            return Ok(false);
        }
        let statistics = [
            Some(snapshot.count as f64),
            Some(number_value(&snapshot.sum)),
            snapshot.min.as_ref().map(number_value),
            snapshot.max.as_ref().map(number_value),
            snapshot.last.as_ref().map(number_value),
        ];
        if statistics.iter().any(|value| value.is_some_and(|value| !value.is_finite())) {
            return Err(OutpostError::NonFiniteSnapshot);
        }
        let sealed = self
            .call_script(
                &PREPARE_SNAPSHOT,
                &[key.clone(), self.missing_key(&identity)],
                &[
                    if pulled { "1".to_owned() } else { String::new() },
                    snapshot.cold_until.to_string(),
                ],
            )
            .await?;
        if matches!(sealed, RedisValue::Nil) {
            return Ok(false);
        }
        let sealed: Vec<i64> = array(sealed).iter().filter_map(opt_i64).collect();
        let (confirmation, answered) =
            self.ask_confirmation(&identity, &customer, snapshot, sealed, renew).await?;
        let applied = confirmation
            .as_ref()
            .map(|confirmation| confirmation.snapshot.clone())
            .unwrap_or_else(|| snapshot.clone());
        // Polar did not say which pending events the snapshot counts: no
        // reset count matches, so the state asks again at its next read.
        let resets = match &confirmation {
            Some(_) if !answered => Some(UNCONFIRMED),
            _ => resets,
        };
        self.apply_snapshot_now(&identity, &applied, confirmation.as_ref(), resets).await?;
        Ok(true)
    }

    /// Asks Polar which of the pending events in the `sealed` buckets,
    /// those the snapshot seals that hold pending events, it counts. A
    /// request that fails leaves its events pending until a later snapshot.
    async fn ask_confirmation(
        self: &Arc<Self>,
        identity: &str,
        customer: &str,
        snapshot: &Snapshot,
        sealed: Vec<i64>,
        renew: Option<&LockRenewer<S>>,
    ) -> Result<(Option<Confirmation>, bool), OutpostError> {
        if sealed.is_empty() {
            return Ok((None, false));
        }
        let mut confirmation =
            Confirmation { snapshot: snapshot.clone(), confirmed: BTreeMap::new() };
        for bucket_start in sealed {
            let pending_key = format!("{}:pending:{identity}:{bucket_start}", self.prefix());
            let ids = self.hkeys(&pending_key).await?;
            for batch in ids.chunks(CONFIRM_BATCH) {
                if let Some(renew) = renew {
                    renew.renew().await?;
                }
                let mut body = customer_arguments(customer);
                let body = body.as_object_mut().expect("customer arguments are objects");
                body.insert("reducer_id".to_owned(), json!(snapshot.reducer_id));
                body.insert("bucket_start".to_owned(), json!(bucket_start));
                body.insert("ids".to_owned(), json!(batch));
                let body = serde_json::to_vec(&body)
                    .map_err(|error| OutpostError::DecodeResponse(error.to_string()))?;
                let answer: Confirmed = match self
                    .request(
                        Method::POST,
                        "v1/outpost/confirm",
                        Some(body),
                        Some(self.confirm_timeout),
                    )
                    .await
                {
                    Ok(answer) => answer,
                    Err(
                        error @ (OutpostError::Http(_)
                        | OutpostError::Timeout
                        | OutpostError::Status { .. }),
                    ) => {
                        let _ = error;
                        return Ok((Some(confirmation), false));
                    }
                    Err(error) => return Err(error),
                };
                confirmation.confirmed.entry(bucket_start).or_default().extend(answer.ids);
                if answer.snapshot.version >= confirmation.snapshot.version {
                    confirmation.snapshot = answer.snapshot;
                }
            }
        }
        Ok((Some(confirmation), true))
    }

    /// Settles the confirmed events and applies the snapshot in one
    /// transaction: a read sees the bucket either fully local or as Polar's
    /// total plus what is still pending.
    async fn apply_snapshot_now(
        self: &Arc<Self>,
        identity: &str,
        snapshot: &Snapshot,
        confirmation: Option<&Confirmation>,
        resets: Option<i64>,
    ) -> Result<(), OutpostError> {
        let key = format!("{}:state:{identity}", self.prefix());
        let mut args = vec![
            snapshot.cold_until.to_string(),
            snapshot.version.to_string(),
            snapshot.count.to_string(),
            format_num(number_value(&snapshot.sum)),
            snapshot.min.as_ref().map(|value| format_num(number_value(value))).unwrap_or_default(),
            snapshot.max.as_ref().map(|value| format_num(number_value(value))).unwrap_or_default(),
            resets.map(|resets| resets.to_string()).unwrap_or_default(),
            if snapshot.is_billed == Some(true) { "1".to_owned() } else { String::new() },
        ];
        // A unique reducer's snapshot, even with no value, carries its
        // hashes, as an empty string at least.
        if let Some(hashes) = &snapshot.unique_hashes {
            args.push("u".to_owned());
            args.extend(unique_values(Some(hashes)));
        }
        if let (Some(last_at), Some(last)) = (snapshot.last_at, snapshot.last.as_ref()) {
            args.push(last_entry(last_at, number_value(last)));
        }
        let confirmed: BTreeMap<(String, i64), Vec<String>> = confirmation
            .map(|confirmation| {
                confirmation
                    .confirmed
                    .iter()
                    .filter(|(_, ids)| !ids.is_empty())
                    .map(|(bucket_start, ids)| ((identity.to_owned(), *bucket_start), ids.clone()))
                    .collect()
            })
            .unwrap_or_default();
        if confirmed.is_empty() {
            self.call_script(&APPLY_SNAPSHOT, &[key], &args).await?;
            return Ok(());
        }
        let (confirm_keys, confirm_args) = confirm_arguments(&self.prefix(), "", &confirmed);
        for whole in [false, true] {
            let mut pipe = redis::pipe();
            pipe.atomic();
            pipe.cmd("HGETALL").arg(&key);
            append_script(&mut pipe, &CONFIRM, whole, &confirm_keys, &confirm_args);
            append_script(&mut pipe, &APPLY_SNAPSHOT, whole, std::slice::from_ref(&key), &args);
            let executed = {
                let mut connection = self.connection().await?;
                pipe.query_async::<Vec<RedisValue>>(&mut connection).await
            };
            match self.check_redis(executed).await {
                Ok(_) => return Ok(()),
                // The server lost its cache, as after a restart: running the
                // scripts whole reloads them.
                Err(OutpostError::Redis(message)) if whole || !message.contains("NOSCRIPT") => {
                    return Err(OutpostError::Redis(message));
                }
                Err(_) => continue,
            }
        }
        Ok(())
    }
}

/// The confirm script's keys and arguments: a state and pending hash per
/// group, plus a settled hash in ack and reject mode.
fn confirm_arguments(
    prefix: &str,
    mode: &str,
    groups: &BTreeMap<(String, i64), Vec<String>>,
) -> (Vec<String>, Vec<String>) {
    let mut keys = Vec::new();
    let mut args = vec![mode.to_owned()];
    for ((identity, bucket_start), ids) in groups {
        keys.push(format!("{prefix}:state:{identity}"));
        keys.push(format!("{prefix}:pending:{identity}:{bucket_start}"));
        if !mode.is_empty() {
            keys.push(format!("{prefix}:settled:{identity}:{bucket_start}"));
        }
        args.push(bucket_start.to_string());
        args.push(ids.len().to_string());
        args.extend(ids.iter().cloned());
    }
    (keys, args)
}

fn append_script(
    pipe: &mut redis::Pipeline,
    script: &LuaScript,
    whole: bool,
    keys: &[String],
    args: &[String],
) {
    let command = pipe.cmd(if whole { "EVAL" } else { "EVALSHA" });
    command.arg(if whole { script.code() } else { script.sha() });
    command.arg(keys.len());
    for key in keys {
        command.arg(key);
    }
    for argument in args {
        command.arg(argument);
    }
}

/// Brings the connection back, one bounded wait apart, until Redis answers.
async fn reconnect<S, B>(shared: Arc<Shared<S>>)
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
        if !shared.running.load(Ordering::SeqCst) || shared.shutting_down().await {
            return;
        }
        let answered = match shared.redis.get_multiplexed_async_connection().await {
            Ok(mut connection) => {
                match redis::cmd("PING").query_async::<RedisValue>(&mut connection).await {
                    Ok(_) => Some(connection),
                    Err(_) => None,
                }
            }
            Err(_) => None,
        };
        if let Some(connection) = answered {
            *shared.conn.write().await = Some(connection);
            shared.redis_available.store(true, Ordering::SeqCst);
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
async fn pull_on_time<S, B>(shared: Arc<Shared<S>>, mut shutdown: watch::Receiver<bool>)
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
    async fn renew(&self) -> Result<(), OutpostError> {
        self.shared.extend_lock(&self.key, &self.token, self.ttl).await.map(|_| ())
    }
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
    fn new(inner: Arc<LockRenewer<S>>, ttl: u64) -> Self {
        Self {
            inner,
            extended: AtomicU64::new(0),
            anchor: Instant::now(),
            ttl: Duration::from_secs(ttl),
        }
    }

    async fn renew_throttled(&self) -> Result<(), OutpostError> {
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
