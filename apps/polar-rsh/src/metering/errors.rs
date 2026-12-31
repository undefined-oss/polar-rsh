//! The metering errors, with messages matching upstream's `metering/errors`.
//!
//! `MeteringError` is the base; the specific errors carry the context a
//! merchant needs to decide whether to retry, drop, or surface.

use crate::outpost::OutpostError;

/// Error raised by the metering client. Display strings follow the upstream
/// SDKs.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum MeteringError {
    /// `UnknownMeterError: No meter found matching ...`
    #[error("No meter found matching {0}")]
    UnknownMeter(String),
    /// `InvalidEventError: ...` — the event's metadata doesn't match its
    /// schema, or the identifiers are inconsistent.
    #[error("Invalid event: {0}")]
    InvalidEvent(String),
    /// `IngestRetryableError: ...` — the ingestion endpoint answered with
    /// a transient failure; the queue retries.
    #[error("Ingestion retryable: {0}")]
    IngestRetryable(String),
    /// `IngestRejectedError: ...` — the ingestion endpoint permanently
    /// rejected one or more events.
    #[error("Ingestion rejected events: {0:?}")]
    IngestRejected(Vec<String>),
    /// `MeteringDeliveryError: ...` — the flush timed out with events
    /// still queued.
    #[error("Metering delivery timed out with {0:?} still queued")]
    DeliveryTimeout(Vec<String>),
    /// The underlying Outpost client failed.
    #[error("Outpost failed: {0}")]
    Outpost(OutpostError),
    /// The underlying Polar API request failed.
    #[error("Polar API failed: {0}")]
    Polar(String),
    /// The metering client was used after close.
    #[error("The metering client is closed")]
    Closed,
}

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
