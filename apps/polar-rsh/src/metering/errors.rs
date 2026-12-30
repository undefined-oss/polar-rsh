//! The metering errors, with messages matching upstream's `metering/errors`.
//!
//! `MeteringError` is the base; the specific errors carry the context a
//! merchant needs to decide whether to retry, drop, or surface.

use crate::outpost::OutpostError;

/// Error raised by the metering client. Display strings follow the upstream
/// SDKs.
#[derive(Debug, Clone, PartialEq)]
pub enum MeteringError {
    /// `UnknownMeterError: No meter found matching ...`
    UnknownMeter(String),
    /// `InvalidEventError: ...` — the event's metadata doesn't match its
    /// schema, or the identifiers are inconsistent.
    InvalidEvent(String),
    /// `IngestRetryableError: ...` — the ingestion endpoint answered with
    /// a transient failure; the queue retries.
    IngestRetryable(String),
    /// `IngestRejectedError: ...` — the ingestion endpoint permanently
    /// rejected one or more events.
    IngestRejected(Vec<String>),
    /// `MeteringDeliveryError: ...` — the flush timed out with events
    /// still queued.
    DeliveryTimeout(Vec<String>),
    /// The underlying Outpost client failed.
    Outpost(OutpostError),
    /// The underlying Polar API request failed.
    Polar(String),
    /// The metering client was used after close.
    Closed,
}

impl std::fmt::Display for MeteringError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownMeter(meter) => write!(f, "No meter found matching {meter}"),
            Self::InvalidEvent(message) => write!(f, "Invalid event: {message}"),
            Self::IngestRetryable(message) => write!(f, "Ingestion retryable: {message}"),
            Self::IngestRejected(ids) => {
                write!(f, "Ingestion rejected events: {ids:?}")
            }
            Self::DeliveryTimeout(ids) => {
                write!(f, "Metering delivery timed out with {ids:?} still queued")
            }
            Self::Outpost(error) => write!(f, "Outpost failed: {error}"),
            Self::Polar(message) => write!(f, "Polar API failed: {message}"),
            Self::Closed => write!(f, "The metering client is closed"),
        }
    }
}

impl std::error::Error for MeteringError {}

/// Why the queue dropped events: a retryable error clears on its own, a
/// permanent one never will.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DropReason {
    /// The ingestion endpoint permanently refused the events.
    PermanentError,
    /// The queue closed with the events still inside.
    QueueClosed,
}

impl DropReason {
    /// The string upstream passes to the rejection hook.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PermanentError => "permanent_error",
            Self::QueueClosed => "queue_closed",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_display_messages_match_upstream() {
        assert_eq!(UnknownMeter("my_meter".into()).to_string(), "No meter found matching my_meter");
        assert_eq!(
            IngestRejected(vec!["event-1".into()]).to_string(),
            "Ingestion rejected events: [\"event-1\"]"
        );
    }

    use MeteringError::*;
}
