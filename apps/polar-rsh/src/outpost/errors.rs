//! Outpost errors, with messages matching Polar's upstream SDKs: the
//! vendored scenario harness string-matches them.

/// Error raised by the Outpost client. Display strings follow the upstream
/// SDKs; [`Self::kind`] names the upstream error class the adapter reports.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum OutpostError {
    /// `PolarOutpostError: Polar refused Outpost`
    #[error("Polar refused Outpost")]
    Refused,
    /// `PolarOutpostError: Outpost stopped`
    #[error("Outpost stopped")]
    Stopped,
    /// `NotReadyError: Customer snapshot is not ready`
    #[error("Customer snapshot is not ready")]
    NotReady,
    /// `NotReadyError: Outpost cannot read an unconfirmed bucket extremum`
    #[error("Outpost cannot read an unconfirmed bucket extremum")]
    NotReadyExtremum,
    /// `UnavailableRedisError: Redis is unavailable`
    #[error("Redis is unavailable")]
    RedisUnavailable,
    /// `UnknownMeterError: Outpost reduces no meter {0}`
    #[error("Outpost reduces no meter {0}")]
    UnknownMeter(String),
    /// `ValueError: Outpost needs an external_id on every event`
    #[error("Outpost needs an external_id on every event")]
    MissingExternalId,
    /// `ValueError: Provide exactly one customer_id or external_customer_id`
    #[error("Provide exactly one customer_id or external_customer_id")]
    AmbiguousCustomer,
    /// `ValueError: Provide exactly one meter_id or external_meter_id`
    #[error("Provide exactly one meter_id or external_meter_id")]
    AmbiguousMeter,
    /// `ValueError: Provide exactly one benefit_id or external_benefit_id`
    #[error("Provide exactly one benefit_id or external_benefit_id")]
    AmbiguousBenefit,
    /// `ValueError: Provide at most one member_id or external_member_id`
    #[error("Provide at most one member_id or external_member_id")]
    AmbiguousMember,
    /// `ValueError: Event timestamps must include a timezone`
    #[error("Event timestamps must include a timezone")]
    MissingTimezone,
    /// `ValueError: Aggregation values must be finite`
    #[error("Aggregation values must be finite")]
    NonFinite,
    /// `ValueError: Snapshot values must be finite`
    #[error("Aggregation values must be finite")]
    NonFiniteSnapshot,
    /// `RuntimeError: Use Outpost inside an async with block`
    #[error("Use Outpost inside an async with block")]
    NotRunning,
    /// `RuntimeError: Outpost is already connected`
    #[error("Outpost is already connected")]
    AlreadyConnected,
    /// A lost link to Redis; reads and writes fail fast until it answers
    /// again. Plays upstream's connection-kind `RedisError`.
    #[error("Redis is unavailable")]
    RedisLost,
    /// A Redis error other than a lost link.
    #[error("RedisError: {0}")]
    Redis(String),
    /// An HTTP transport failure. Plays upstream's `httpx` transport errors.
    #[error("{0}")]
    Http(String),
    /// The request did not complete before its deadline.
    #[error("request timed out")]
    Timeout,
    /// A non-success HTTP status, with the `Retry-After` delay when Polar
    /// sent one. Plays upstream's `HTTPStatusError`.
    #[error("HTTP error status: {status}")]
    Status { status: u16, retry_after: Option<f64> },
    /// `PolarOutpostError: Polar rejected the pull`
    #[error("Polar rejected the pull")]
    RejectedPull,
    /// Building the request failed.
    #[error("failed to build request: {0}")]
    BuildRequest(String),
    /// Decoding a response failed.
    #[error("failed to decode response: {0}")]
    DecodeResponse(String),
}

impl OutpostError {
    /// The upstream error class this error plays. The stdio adapter reports
    /// errors as `"{kind}: {message}"`, matching the Python harness clients.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Refused | Self::Stopped | Self::RejectedPull | Self::RedisUnavailable => {
                "PolarOutpostError"
            }
            Self::NotReady | Self::NotReadyExtremum => "NotReadyError",
            Self::UnknownMeter(_) => "UnknownMeterError",
            Self::RedisLost | Self::Redis(_) => "RedisError",
            Self::Http(_) => "HttpError",
            Self::Timeout => "TimeoutError",
            Self::Status { .. } => "HTTPStatusError",
            Self::NotRunning | Self::AlreadyConnected => "RuntimeError",
            Self::DecodeResponse(_) => "DecodeError",
            Self::MissingExternalId
            | Self::AmbiguousCustomer
            | Self::AmbiguousMeter
            | Self::AmbiguousBenefit
            | Self::AmbiguousMember
            | Self::MissingTimezone
            | Self::NonFinite
            | Self::NonFiniteSnapshot => "ValueError",
            Self::BuildRequest(_) => "BuildRequestError",
        }
    }

    /// Whether a failure of this kind may pass on its own: a failure that
    /// may not stops the instance until a pull succeeds. Plays upstream's
    /// `_is_transient_error`.
    pub(crate) fn is_transient(&self) -> bool {
        matches!(self, Self::Http(_) | Self::Timeout | Self::Status { .. } | Self::RedisLost)
    }
}

impl From<redis::RedisError> for OutpostError {
    fn from(error: redis::RedisError) -> Self {
        if is_lost(&error) { Self::RedisLost } else { Self::Redis(error.to_string()) }
    }
}

/// Whether reads and writes must fail fast until Redis answers again. Plays
/// upstream's `RedisConnectionError`, `RedisTimeoutError`, and read-only
/// failover handling.
pub(crate) fn is_lost(error: &redis::RedisError) -> bool {
    is_read_only(error)
        || error.is_connection_dropped()
        || error.is_connection_refusal()
        || error.is_timeout()
}

/// A failover left the connection on the old primary, now a replica.
pub(crate) fn is_read_only(error: &redis::RedisError) -> bool {
    matches!(error.kind(), redis::ErrorKind::Server(redis::ServerErrorKind::ReadOnly))
        || error.to_string().contains("READONLY")
}
