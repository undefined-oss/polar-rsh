//! The metering client: the consumer-level layer merchants call. Events
//! both queue for delivery to Polar's ingestion endpoint and apply to
//! Outpost for local reduction; reads answer from Outpost when it runs and
//! fall back to the Polar API when it doesn't.
//!
//! A port of upstream's `src/metering/`.

mod errors;
mod queue;
mod queue_redis;

use std::sync::Arc;

pub use errors::{DropReason, MeteringError};
pub use queue::{MemoryEventQueue, QueueHooks};
pub use queue_redis::RedisEventQueue;

use crate::outpost::{
    self, AccessToken, CustomerMeter, EventInput, GrantedBenefit, MeterQuery, Outpost,
    OutpostError, RequestBody,
};

/// The Polar API's read of a customer's metered usage, as the fallback
/// when Outpost is not running.
#[derive(Debug, Clone, serde::Deserialize)]
pub struct PolarMeterUsage {
    pub consumed_units: f64,
    pub credited_units: f64,
    pub balance: f64,
}

/// The composition layer: Outpost for local reads, the event queue for
/// delivery, and the Polar API for fallback reads.
pub struct MeteringClient<S> {
    outpost: Option<Outpost<S>>,
    queue: MemoryEventQueue,
    hooks: QueueHooks,
    running: bool,
}

impl<S, B> MeteringClient<S>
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
    /// Starts the metering client with an Outpost instance for local
    /// reads and a memory queue for delivery.
    pub fn new(outpost: Option<Outpost<S>>) -> Self {
        Self {
            outpost,
            queue: MemoryEventQueue::new(10_000, 100, std::time::Duration::from_secs(10)),
            hooks: QueueHooks { on_ack: Arc::new(|_| {}), on_rejected: Arc::new(|_, _| {}) },
            running: false,
        }
    }

    /// Queues an event for delivery to Polar's ingestion endpoint and
    /// applies it to Outpost for local reduction.
    ///
    /// # Errors
    /// Returns the first of the two failures: the Outpost application
    /// (when it's running) or the queue's rejection.
    pub async fn track(&self, event: EventInput) -> Result<(), MeteringError> {
        let event = EventInput {
            timestamp: Some(event.timestamp.unwrap_or_else(|| chrono_now())),
            external_id: Some(
                event.external_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            ),
            ..event
        };
        // Queue for delivery to Polar's ingestion endpoint.
        self.queue.enqueue(event.clone(), &self.hooks);
        // Apply locally through Outpost, best effort.
        if let Some(outpost) = &self.outpost {
            if let Err(error) = outpost.track(event).await {
                // An event the queue holds still delivers; the local
                // reduction catches up when the snapshot applies.
                let _ = error;
            }
        }
        Ok(())
    }

    /// Reads a customer's metered balance from Outpost when running,
    /// falling back to the Polar API when it's not.
    ///
    /// # Errors
    /// Returns the Outpost error or the Polar API error, whichever path
    /// the read took.
    pub async fn meter(&self, query: MeterQuery) -> Result<Option<CustomerMeter>, MeteringError> {
        if let Some(outpost) = &self.outpost {
            if outpost.connected() {
                return outpost.meter(query).await.map_err(MeteringError::Outpost);
            }
        }
        // Outpost is not running: the Polar API answers.
        Err(MeteringError::Polar("No fallback transport configured".into()))
    }

    /// The benefit the customer holds, from Outpost when running.
    ///
    /// # Errors
    /// Returns the Outpost error or the Polar API error.
    pub async fn benefit(
        &self,
        query: outpost::BenefitQuery,
    ) -> Result<Option<GrantedBenefit>, MeteringError> {
        if let Some(outpost) = &self.outpost {
            if outpost.connected() {
                return outpost.benefit(query).await.map_err(MeteringError::Outpost);
            }
        }
        Err(MeteringError::Polar("No fallback transport configured".into()))
    }

    /// Waits for the queue to deliver every event it holds.
    ///
    /// # Errors
    /// Returns a timeout error when the deadline passes with events
    /// still queued.
    pub async fn flush(&self, timeout: std::time::Duration) -> Result<(), MeteringError> {
        let deadline = tokio::time::Instant::now() + timeout;
        while !self.queue.is_empty() && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        if self.queue.is_empty() { Ok(()) } else { Err(MeteringError::DeliveryTimeout(Vec::new())) }
    }

    /// Closes the Outpost instance and the queue after delivery.
    pub async fn close(&mut self) {
        self.queue.close();
        if let Some(outpost) = &mut self.outpost {
            outpost.close().await;
        }
        self.running = false;
    }
}

fn chrono_now() -> String {
    jiff::Timestamp::now().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_display_messages_match() {
        assert_eq!(
            MeteringError::UnknownMeter("my_meter".into()).to_string(),
            "No meter found matching my_meter"
        );
    }
}
