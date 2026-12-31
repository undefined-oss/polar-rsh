//! The Outpost client: reduces events locally in Redis, pulls snapshots and
//! benefit grants from Polar, and answers reads while Polar is unreachable.
//!
//! This is a port of Polar's upstream Python and TypeScript clients. Their
//! structure is kept method by method, so the vendored cross-language
//! scenario harness — the executable specification — passes unchanged
//! against this client. What the harness does not exercise is not ported:
//! telemetry (it runs with telemetry off), the buffered-ingest settlement
//! callbacks, and applying `customer.state_changed` webhooks.
//!
//! The module's files follow the concerns: this file carries the merchant
//! surface (`Outpost`, its builder, and the lifecycle), `wire` the JSON
//! shapes, `endpoint` the HTTP plumbing, `shared` the state cells,
//! `redis` the store commands, `read` the read and cold-fetch machinery,
//! `pull` the pull loop, and `apply` the snapshot reconciliation.

use std::{
    collections::HashMap,
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

use http::Method;
use serde_json::Map;
use tokio::sync::watch;
use url::Url;

use super::{
    KEY_VERSION, RequestBody,
    endpoint::PolarEndpoint,
    errors::OutpostError,
    event::{EventInput, customer_key},
    reducer::{Reducer, ReducerKind, ReducerMeter, get_bucket_start, match_event, with_matchers},
    scripts::WRITE_BUCKET,
    shared::{ConfigState, FetchEvent, Shared, json_number, leaf},
    state::{ReducerState, consumed_units, statistics_of},
    token::{AccessToken, POLAR_VERSION},
    wire::{
        BenefitQuery, Configuration, ConfigurationBenefit, CustomerMeter, GrantedBenefit,
        MeterQuery,
    },
};

/// Where a configuration comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ConfigureSource {
    /// The organization's copy in Redis: each token reloads it once the
    /// pull hash says the configuration changed.
    Redis,
    /// Polar, storing both copies.
    Polar,
    /// The shared identity key, or Polar when Redis holds none.
    Either,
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
        if shared.lifecycle.running.load(Ordering::SeqCst) {
            return Err(OutpostError::AlreadyConnected);
        }
        shared.polar.configured.store(false, Ordering::SeqCst);
        shared.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.pull_retry_at = 0;
            next.configuration_revision = None;
            next.resets = None;
            next.failure = None;
            Arc::new(next)
        });
        // The reporting rides along: providers, instruments, and the
        // connection id its spans carry.
        shared.telemetry.start();
        let mut connect = shared.telemetry.span("outpost.redis.connect", &[]);
        let connection = shared.connect_redis().await;
        if let Err(error) = &connection {
            connect.error(error);
        }
        drop(connect);
        let connection = connection?;
        *shared.store.conn.write().await = Some(connection);
        shared.store.available.store(true, Ordering::SeqCst);
        shared.lifecycle.running.store(true, Ordering::SeqCst);
        let result = async {
            shared.configure(ConfigureSource::Either).await?;
            // The scripts wait cached on the server: every later call is one
            // EVALSHA.
            shared.prewarm_scripts().await?;
            shared.load_pull().await?;
            let (shutdown, receiver) = watch::channel(false);
            // The telemetry flusher's shutdown signal: only the feature's
            // task watches it.
            #[cfg(feature = "usage-tracking-telemetry")]
            let shutdown_receiver = receiver.clone();
            *shared.lifecycle.shutdown.lock().await = Some(shutdown);
            let puller = shared.clone();
            shared.spawn_task(async move {
                super::pull::pull_on_time(puller, receiver).await;
            });
            // The telemetry flush rides alongside the pull: whatever the
            // reads do, the buffer reaches the shared Redis on time.
            #[cfg(feature = "usage-tracking-telemetry")]
            if shared.telemetry.is_enabled() {
                let reporter = shared.clone();
                shared.spawn_task(async move {
                    super::pull::report_on_time(reporter, shutdown_receiver).await;
                });
            }
            Ok(())
        }
        .await;
        if result.is_err() {
            // The failed start leaves nothing behind: a fresh one rebuilds
            // from the configuration.
            shared.store.available.store(false, Ordering::SeqCst);
            shared.lifecycle.running.store(false, Ordering::SeqCst);
            *shared.store.conn.write().await = None;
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
        // The last exports reach the shared Redis before the connection
        // goes, as upstream's exit pushes before it closes.
        shared.push_telemetry().await;
        let _ = tokio::time::timeout(Duration::from_secs(30), async {
            if let Some(pulling) = shared.pipeline.pulling.lock().await.clone() {
                pulling.wait().await;
            }
            let fetching: Vec<Arc<FetchEvent>> =
                shared.fetches.requesting.lock().await.values().cloned().collect();
            for event in fetching {
                event.wait().await;
            }
            let _applying = shared.pipeline.applying.lock().await;
        })
        .await;
        // Signal first, as upstream cancels its task group: every loop
        // leaves at its next boundary, releasing the locks it holds on the
        // way out. The sender stays: the loops read it while they unwind.
        if let Some(shutdown) = shared.lifecycle.shutdown.lock().await.as_ref() {
            let _ = shutdown.send(true);
        }
        // Join the unwinding, bounded: the loops exit on their own and the
        // join returns promptly. Anything still stuck past the ceiling is
        // the safety net, as upstream's prompt cancellation makes its
        // aclose return without one.
        let mut tasks: Vec<tokio::task::JoinHandle<()>> =
            leaf(shared.lifecycle.tasks.lock()).drain(..).collect();
        let _ = tokio::time::timeout(Duration::from_secs(30), async {
            for task in tasks.iter_mut() {
                let _ = task.await;
            }
        })
        .await;
        for task in tasks {
            task.abort();
        }
        let _ = shared.lifecycle.shutdown.lock().await.take();
        *shared.store.conn.write().await = None;
        shared.store.available.store(false, Ordering::SeqCst);
        shared.lifecycle.running.store(false, Ordering::SeqCst);
        shared.polar.configured.store(false, Ordering::SeqCst);
        shared.fleet.rcu(|fleet| {
            let mut next = (**fleet).clone();
            next.failure = None;
            Arc::new(next)
        });
        shared.polar.configuration.store(Arc::new(ConfigState::default()));
        shared.fetches.requesting.lock().await.clear();
        *shared.pipeline.pulling.lock().await = None;
        *shared.fetches.fetched_poll.lock().await = None;
        shared.telemetry.shutdown();
        leaf(shared.fetches.queued.lock()).clear();
    }

    /// Whether the instance serves: configured, with Redis answering and no
    /// failure standing.
    pub fn connected(&self) -> bool {
        self.shared.connected()
    }

    /// Hands this instance's OpenTelemetry exports to the shared Redis,
    /// where the next pull relays them to Polar. Does nothing when the
    /// feature or the environment turned the reporting off.
    pub async fn flush_telemetry(&self) {
        self.shared.push_telemetry().await;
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

    /// Settles the events Polar's ingestion API acknowledged: their pending
    /// usage in Redis counts nothing further, and the identities the reply
    /// names get a snapshot now rather than at the customer's next change.
    ///
    /// # Errors
    /// Returns an error if Redis is unavailable or the settlement cannot
    /// run.
    pub async fn on_ack(&self, events: &[EventInput]) -> Result<(), OutpostError> {
        guard(self.shared.on_ack(events).await)
    }

    /// Settles the events Polar's ingestion API permanently rejected: their
    /// pending usage counts nothing.
    ///
    /// # Errors
    /// Returns an error if Redis is unavailable or the settlement cannot
    /// run.
    pub async fn on_rejected(
        &self,
        events: &[EventInput],
        reason: &str,
    ) -> Result<(), OutpostError> {
        guard(self.shared.on_rejected(events, reason).await)
    }

    /// Applies a `customer.state_changed` webhook Polar sent: replaces the
    /// grants and the credit meters of a customer Outpost holds, so reads
    /// answer them before the next pull.
    ///
    /// # Errors
    /// Returns an error if Redis is unavailable.
    pub async fn apply(
        &self,
        event: &crate::outpost::event::CustomerStateChanged,
    ) -> Result<(), OutpostError> {
        guard(self.shared.apply(event).await)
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
    pub(super) async fn configure(
        self: &Arc<Self>,
        source: ConfigureSource,
    ) -> Result<bool, OutpostError> {
        self.require_redis().await?;
        let key = match source {
            ConfigureSource::Redis => format!("{}:configuration", self.prefix()),
            _ => self.polar.configuration_key.clone(),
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
                self.set(&self.polar.configuration_key, &dumped).await?;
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
        self.polar.configuration.store(Arc::new(ConfigState {
            prefix,
            reducers,
            matchers,
            benefits,
        }));
        self.polar.configured.store(true, Ordering::SeqCst);
        Ok(true)
    }

    pub(super) fn find_reducer(&self, kind: ReducerKind, meter_id: &str) -> Option<Reducer> {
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

    pub(super) async fn track(self: &Arc<Self>, event: EventInput) -> Result<(), OutpostError> {
        let mut ingest = self.telemetry.measure_ingest();
        let result = self.track_inner(event).await;
        if result.is_err() {
            ingest.failed();
        }
        result
    }

    async fn track_inner(self: &Arc<Self>, event: EventInput) -> Result<(), OutpostError> {
        self.require_running().await?;
        Self::validate(&event)?;
        let parsed = event.parse()?;
        let bucket_start = get_bucket_start(&parsed.timestamp);
        let configuration = self.polar.configuration.load_full();
        let matches = match_event(&configuration.matchers, &parsed)?;
        self.telemetry.record_buckets(matches.len() as u64);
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

    pub(super) async fn meter(
        self: &Arc<Self>,
        query: &MeterQuery,
    ) -> Result<Option<CustomerMeter>, OutpostError> {
        let mut read = self.telemetry.measure_read("meter");
        let result = self.meter_inner(query).await;
        match &result {
            Ok(Some(_)) => read.set_outcome("ready"),
            Ok(None) => read.set_outcome("unknown_customer"),
            Err(error) => read.failed(error),
        }
        result
    }

    async fn meter_inner(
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
    pub(super) async fn actor(
        self: &Arc<Self>,
        customer_id: Option<&str>,
        external_customer_id: Option<&str>,
    ) -> Result<(), OutpostError> {
        let mut read = self.telemetry.measure_read("actor");
        let result = self.actor_inner(customer_id, external_customer_id).await;
        match &result {
            Ok(()) => read.set_outcome("ready"),
            Err(error) => read.failed(error),
        }
        result
    }

    async fn actor_inner(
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

    pub(super) async fn benefit(
        self: &Arc<Self>,
        query: &BenefitQuery,
    ) -> Result<Option<GrantedBenefit>, OutpostError> {
        let mut read = self.telemetry.measure_read("benefit");
        let result = self.benefit_inner(query).await;
        match &result {
            Ok(Some(_)) => read.set_outcome("ready"),
            Ok(None) => read.set_outcome("unknown_customer"),
            Err(error) => read.failed(error),
        }
        result
    }

    async fn benefit_inner(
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
        let super::read::Held::Benefit(held) = held else {
            return Ok(None);
        };
        // A benefit created since the configuration was read: its metadata
        // comes with the next one.
        let configuration = self.polar.configuration.load_full();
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
}
