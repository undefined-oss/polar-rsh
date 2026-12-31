//! The unified Polar facade: one builder, one surface, the usage-tracking
//! client merchants see. Composes the Outpost client (when a Redis is
//! provided), the event queue (memory by default, Redis opt-in), and the
//! Polar API fallback into one object, matching upstream's `createPolar()`.

use std::time::Duration;

use super::{
    CustomerMeter, EventInput, EventSchemas, GrantedBenefit, MeteringClient, MeteringError,
};
use crate::outpost::{AccessToken, Outpost, POLAR_VERSION};

/// The environment the client runs against.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Environment {
    /// `https://api.polar.sh` — the live API.
    #[default]
    Production,
    /// `https://api.sandbox.polar.sh` — the sandbox.
    Sandbox,
}

impl Environment {
    /// The base URL every request rides.
    pub fn base_url(&self) -> &'static str {
        match self {
            Self::Production => "https://api.polar.sh",
            Self::Sandbox => "https://api.sandbox.polar.sh",
        }
    }
}

impl std::fmt::Display for Environment {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Production => "production",
            Self::Sandbox => "sandbox",
        })
    }
}

/// Which event queue the builder creates: the in-memory default, or the
/// Redis-backed one that shares a stream across processes.
#[derive(Debug, Clone)]
pub enum QueueChoice {
    /// Batches in memory, delivers on a background task. The default.
    Memory,
    /// Lands events in a Redis stream, so every instance sharing the
    /// stream delivers together.
    Redis { stream: String },
}

/// The one constructor call: composes the Outpost client, the event
/// queue, and the Polar API fallback into one facade.
///
/// Defaults to production with a memory queue and the latest API version
/// the crate supports.
pub struct PolarBuilder {
    access_token: Option<AccessToken>,
    environment: Environment,
    redis_url: Option<String>,
    queue: QueueChoice,
    queue_redis_url: Option<String>,
    schemas: EventSchemas,
    polar_version: Option<String>,
}

impl PolarBuilder {
    /// Start with the access token. Pass `None` for no authentication.
    pub fn new(access_token: impl Into<Option<AccessToken>>) -> Self {
        Self {
            access_token: access_token.into(),
            environment: Environment::default(),
            redis_url: None,
            queue: QueueChoice::Memory,
            queue_redis_url: None,
            schemas: EventSchemas::new(),
            polar_version: None,
        }
    }

    /// The environment: production (default) or sandbox.
    pub fn environment(mut self, environment: Environment) -> Self {
        self.environment = environment;
        self
    }

    /// Enables the offline Outpost client over this Redis URL: reads
    /// answer from Redis, Polar corrects itself every 30 seconds.
    /// Without it, reads go to the Polar API.
    pub fn outpost(mut self, redis_url: impl Into<String>) -> Self {
        self.redis_url = Some(redis_url.into());
        self
    }

    /// The event queue: the in-memory default, or a Redis stream shared
    /// across processes. Without a Redis URL for the queue, the memory
    /// queue runs.
    pub fn event_queue(
        mut self,
        choice: QueueChoice,
        redis_url: impl Into<Option<String>>,
    ) -> Self {
        self.queue = choice;
        self.queue_redis_url = redis_url.into();
        self
    }

    /// The schemas a config declares, by event name.
    pub fn schemas(mut self, schemas: EventSchemas) -> Self {
        self.schemas = schemas;
        self
    }

    /// Overrides the API version every request names. The default is the
    /// latest the crate supports.
    pub fn polar_version(mut self, version: impl Into<String>) -> Self {
        self.polar_version = Some(version.into());
        self
    }

    /// Builds the unified client over a caller-supplied Tower transport.
    /// Creates the Outpost (when configured), the event queue, and the
    /// fallback, and starts everything the facade needs.
    ///
    /// # Errors
    /// Returns an error if the Outpost cannot connect to Redis, or the
    /// Redis event queue cannot open its stream.
    /// Builds the unified client over a reqwest-compatible transport.
    /// Available with the `usage-tracking-reqwest` feature.
    ///
    /// # Errors
    /// Returns an error if the Outpost cannot connect to Redis.
    #[cfg(feature = "usage-tracking-reqwest")]
    pub async fn build<S>(self, transport: S) -> Result<Polar<S>, MeteringError>
    where
        S: tower::Service<
                http::Request<crate::outpost::RequestBody>,
                Response = http::Response<reqwest::Body>,
            > + Clone
            + Send
            + Sync
            + 'static,
        S::Future: Send,
        S::Error: std::error::Error + Send + Sync + 'static,
    {
        self.build_with_body(transport).await
    }
}

impl PolarBuilder {
    /// Builds over a transport with any body type, so merchants bringing
    /// their own Tower service (not reqwest) compile without the
    /// `usage-tracking-reqwest` feature.
    ///
    /// # Errors
    /// Returns an error if the Outpost cannot connect to Redis.
    pub async fn build_with_body<S, B>(self, transport: S) -> Result<Polar<S>, MeteringError>
    where
        S: tower::Service<http::Request<crate::outpost::RequestBody>, Response = http::Response<B>>
            + Clone
            + Send
            + Sync
            + 'static,
        S::Future: Send,
        S::Error: std::error::Error + Send + Sync + 'static,
        B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
        B::Error: std::error::Error + Send + Sync + 'static,
    {
        let authorization = self
            .access_token
            .as_ref()
            .map(AccessToken::to_header)
            .transpose()
            .map_err(|error| MeteringError::Polar(error.to_string()))?;
        let base_url =
            url::Url::parse(self.environment.base_url()).expect("the environment's URL parses");
        let polar_version = self.polar_version.unwrap_or_else(|| POLAR_VERSION.to_owned());

        // The Outpost client: offline reads from Redis, when a Redis URL
        // was provided. Without it, reads go to the Polar API.
        let outpost = match self.redis_url {
            Some(redis_url) => {
                let mut outpost = Outpost::builder(self.access_token.clone())
                    .base_url(base_url.clone())
                    .polar_version(polar_version.clone())
                    .build_with(transport.clone(), &redis_url)
                    .map_err(MeteringError::Outpost)?;
                outpost.start().await.map_err(MeteringError::Outpost)?;
                Some(outpost)
            }
            None => None,
        };

        let metering =
            MeteringClient::new(outpost, transport, base_url, authorization, polar_version)
                .with_schemas(self.schemas);

        Ok(Polar { metering })
    }
}

/// The unified Polar client: the usage-tracking surface merchants see.
/// Construct one with [`Polar::builder`] and share it for the life of
/// your application.
///
/// Without the `usage-tracking` feature this type does not exist.
///
/// ```no_run
/// use bytes::Bytes;
/// use http_body_util::Full;
/// use polar_rsh::{
///     metering::{Environment, Polar},
///     outpost::{AccessToken, RequestBody},
/// };
/// use tower::util::service_fn;
///
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// // Bring your own transport; the `usage-tracking-reqwest` feature
/// // ships a ready-made one over reqwest.
/// let transport = service_fn(|_: http::Request<RequestBody>| async {
///     Ok::<_, std::convert::Infallible>(http::Response::new(Full::<Bytes>::default()))
/// });
/// let mut polar = Polar::builder(AccessToken::try_new("polar_oat_000")?)
///     .environment(Environment::Sandbox)
///     .outpost("redis://127.0.0.1:6379/0")
///     .build_with_body(transport)
///     .await?;
///
/// let customer = polar.actor().external_customer_id("user_123");
/// customer.warmup().await;
/// polar.close().await;
/// # Ok(())
/// # }
/// ```
pub struct Polar<S> {
    metering: MeteringClient<S>,
}

impl Polar<()> {
    /// Creates a builder with the access token and production defaults.
    /// Pass `None` for no authentication.
    pub fn builder(access_token: impl Into<Option<AccessToken>>) -> PolarBuilder {
        PolarBuilder::new(access_token)
    }
}

impl<S, B> Polar<S>
where
    S: tower::Service<http::Request<crate::outpost::RequestBody>, Response = http::Response<B>>
        + Clone
        + Send
        + Sync
        + 'static,
    S::Future: Send,
    S::Error: std::error::Error + Send + Sync + 'static,
    B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    /// A customer-bound helper: carries the identity so every call
    /// pre-fills it.
    ///
    /// ```no_run
    /// # use bytes::Bytes;
    /// # use http_body_util::Full;
    /// # use polar_rsh::metering::Polar;
    /// # use polar_rsh::outpost::{AccessToken, RequestBody};
    /// # use tower::util::service_fn;
    /// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
    /// # let transport = service_fn(|_: http::Request<RequestBody>| async {
    /// #     Ok::<_, std::convert::Infallible>(http::Response::new(Full::<Bytes>::default()))
    /// # });
    /// # let polar = Polar::builder(AccessToken::try_new("token")?)
    /// #     .build_with_body(transport)
    /// #     .await?;
    /// let customer = polar.actor().external_customer_id("user_123");
    /// # Ok(())
    /// # }
    /// ```
    pub fn actor(&self) -> super::ActorBuilder<'_, S> {
        super::ActorBuilder { polar: self, input: super::ActorInput::default() }
    }

    /// Queues an event for delivery to Polar's ingestion endpoint and
    /// applies it to Outpost for local reduction.
    ///
    /// # Errors
    /// Returns [`MeteringError::InvalidEvent`] when the metadata doesn't
    /// match the event's schema.
    pub async fn track(&self, event: EventInput) -> Result<(), MeteringError> {
        self.metering.track(event).await
    }

    /// Reads a customer's metered balance from Outpost when running,
    /// falling back to the Polar API when it's not.
    ///
    /// # Errors
    /// Returns the Outpost error or the Polar API error, whichever path
    /// the read took.
    pub async fn meter(
        &self,
        query: crate::outpost::MeterQuery,
    ) -> Result<Option<CustomerMeter>, MeteringError> {
        self.metering.meter(query).await
    }

    /// The benefit the customer holds, from Outpost when running, falling
    /// back to the Polar API when it's not.
    ///
    /// # Errors
    /// Returns the Outpost error or the Polar API error.
    pub async fn benefit(
        &self,
        query: crate::outpost::BenefitQuery,
    ) -> Result<Option<GrantedBenefit>, MeteringError> {
        self.metering.benefit(query).await
    }

    /// Fetches a customer's snapshot ahead of the first read, so it
    /// doesn't wait the 5-second timeout.
    pub async fn warmup(&self, customer_id: Option<&str>, external_customer_id: Option<&str>) {
        self.metering.warmup(customer_id, external_customer_id).await;
    }

    /// Waits for the queue to deliver every event it holds.
    ///
    /// # Errors
    /// Returns a timeout error when the deadline passes with events
    /// still queued.
    pub async fn flush(&self, timeout: Duration) -> Result<(), MeteringError> {
        self.metering.flush(timeout).await
    }

    /// Closes the Outpost instance and the queue after delivery.
    pub async fn close(&mut self) {
        self.metering.close().await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_environments_map_to_their_urls() {
        assert_eq!(Environment::Production.base_url(), "https://api.polar.sh");
        assert_eq!(Environment::Sandbox.base_url(), "https://api.sandbox.polar.sh");
        assert_eq!(Environment::default(), Environment::Production);
        assert_eq!(Environment::Sandbox.to_string(), "sandbox");
    }
}
