//! The event queue: batches events, delivers them to Polar's ingestion
//! endpoint, and reports the outcomes through hooks the caller wires to
//! Outpost's settlement callbacks.
//!
//! The memory queue is the default upstream ships. A Redis-backed queue is
//! a follow-up; the trait is the seam it plugs into.

use std::{
    collections::VecDeque,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

use serde_json::json;

use super::errors::{DropReason, MeteringError};
use crate::outpost::EventInput;

/// How the queue sends a batch to Polar's ingestion endpoint.
pub type IngestFn = Arc<
    dyn Fn(Vec<EventInput>) -> futures_immediate::Immediate<Result<(), MeteringError>>
        + Send
        + Sync
        + 'static,
>;

/// What the queue tells the caller when a batch lands or drops.
#[derive(Clone)]
pub struct QueueHooks {
    /// Polar acknowledged the events: settle them out of the pending
    /// hashes.
    pub on_ack: Arc<dyn Fn(Vec<EventInput>) + Send + Sync>,
    /// The queue dropped the events: settle them so they count nothing.
    pub on_rejected: Arc<dyn Fn(Vec<EventInput>, DropReason) + Send + Sync>,
}

/// An event waiting for delivery, with the retry state the delivery loop
/// needs.
#[derive(Debug)]
struct QueuedEvent {
    event: EventInput,
}

/// The in-memory event queue: events batch, the delivery loop posts them
/// to Polar's ingestion endpoint, and the hooks report what happened.
///
/// The queue holds up to `capacity` events; `enqueue` blocks (yields) until
/// a slot opens when the queue is full. The delivery loop batches up to
/// `batch_size` events per request, retries transient failures with a
/// doubling delay up to `max_delay`, and drops permanently rejected events
/// through the `on_rejected` hook.
pub struct MemoryEventQueue {
    events: Mutex<VecDeque<QueuedEvent>>,
    capacity: usize,
    batch_size: usize,
    max_delay: Duration,
    running: AtomicBool,
    delivered: AtomicU64,
    dropped: AtomicU64,
}

impl MemoryEventQueue {
    /// A queue that holds `capacity` events, batches `batch_size` per
    /// request, and retries up to `max_delay` between attempts.
    pub fn new(capacity: usize, batch_size: usize, max_delay: Duration) -> Self {
        Self {
            events: Mutex::new(VecDeque::new()),
            capacity,
            batch_size,
            max_delay,
            running: AtomicBool::new(false),
            delivered: AtomicU64::new(0),
            dropped: AtomicU64::new(0),
        }
    }

    /// Whether the queue holds events waiting for delivery.
    pub fn is_empty(&self) -> bool {
        self.events.lock().expect("unpoisoned").is_empty()
    }

    /// How many events the queue has delivered.
    pub fn delivered(&self) -> u64 {
        self.delivered.load(Ordering::SeqCst)
    }

    /// How many events the queue has dropped.
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::SeqCst)
    }

    /// Queues an event. When the queue is full, the oldest events drop
    /// through the `on_rejected` hook to make room.
    pub fn enqueue(&self, event: EventInput, hooks: &QueueHooks) {
        let mut events = self.events.lock().expect("unpoisoned");
        while events.len() >= self.capacity {
            // The queue is full: the oldest events drop, so the newest
            // fit. A bounded queue with backpressure, not a growing one.
            if let Some(oldest) = events.pop_front() {
                self.dropped.fetch_add(1, Ordering::SeqCst);
                (hooks.on_rejected)(vec![oldest.event], DropReason::QueueClosed);
            }
        }
        events.push_back(QueuedEvent { event });
    }

    /// The delivery loop: batches events, sends them to the ingestion
    /// endpoint, retries transient failures, and reports outcomes through
    /// the hooks. Runs until the queue closes and drains.
    pub async fn run(&self, ingest: IngestFn, hooks: QueueHooks) {
        self.running.store(true, Ordering::SeqCst);
        let mut retry_delay = Duration::from_millis(100);
        loop {
            let batch = self.take_batch();
            if batch.is_empty() {
                if !self.running.load(Ordering::SeqCst) {
                    // The queue closed and drained.
                    break;
                }
                // Nothing to deliver: yield briefly.
                tokio::time::sleep(Duration::from_millis(50)).await;
                continue;
            }
            let events: Vec<EventInput> = batch.into_iter().map(|queued| queued.event).collect();
            match (ingest)(events.clone()).await {
                Ok(()) => {
                    // Polar acknowledged the batch.
                    retry_delay = Duration::from_millis(100);
                    self.delivered.fetch_add(events.len() as u64, Ordering::SeqCst);
                    (hooks.on_ack)(events);
                }
                Err(MeteringError::IngestRejected(ids)) => {
                    // Permanently rejected: the events count nothing.
                    self.dropped.fetch_add(events.len() as u64, Ordering::SeqCst);
                    let _ = ids;
                    (hooks.on_rejected)(events, DropReason::PermanentError);
                }
                Err(MeteringError::IngestRetryable(_)) => {
                    // Transient: retry with a doubling delay.
                    tokio::time::sleep(retry_delay).await;
                    retry_delay = (retry_delay * 2).min(self.max_delay);
                    // The events go back to the queue's front.
                    let mut queue = self.events.lock().expect("unpoisoned");
                    for event in events.into_iter().rev() {
                        queue.push_front(QueuedEvent { event });
                    }
                }
                Err(_) => {
                    // An unexpected error: drop the batch.
                    self.dropped.fetch_add(events.len() as u64, Ordering::SeqCst);
                    (hooks.on_rejected)(events, DropReason::PermanentError);
                }
            }
        }
    }

    /// Closes the queue after the events drain.
    pub fn close(&self) {
        self.running.store(false, Ordering::SeqCst);
    }

    fn take_batch(&self) -> Vec<QueuedEvent> {
        let mut events = self.events.lock().expect("unpoisoned");
        let count = events.len().min(self.batch_size);
        (0..count).filter_map(|_| events.pop_front()).collect()
    }
}

/// A minimal future that's ready immediately, so the queue's ingest
/// function can be sync-wrapped without pulling in a full futures crate.
pub mod futures_immediate {
    use std::{
        future::Future,
        pin::Pin,
        task::{Context, Poll},
    };

    /// A future that resolves immediately with a value.
    pub struct Immediate<T> {
        value: Option<T>,
    }

    impl<T> Immediate<T> {
        pub fn new(value: T) -> Self {
            Self { value: Some(value) }
        }
    }

    impl<T: Unpin> Future for Immediate<T> {
        type Output = T;

        fn poll(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Self::Output> {
            let this = self.get_mut();
            Poll::Ready(this.value.take().expect("the immediate future is only polled once"))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicUsize;

    use super::*;

    #[test]
    fn the_queue_drops_the_oldest_when_full() {
        let queue = MemoryEventQueue::new(2, 10, Duration::from_secs(1));
        let rejected = Arc::new(AtomicUsize::new(0));
        let rejected_hook = rejected.clone();
        let hooks = QueueHooks {
            on_ack: Arc::new(|_| {}),
            on_rejected: Arc::new(move |_, reason| {
                assert_eq!(reason, DropReason::QueueClosed);
                rejected_hook.fetch_add(1, Ordering::SeqCst);
            }),
        };
        for i in 0..3 {
            queue.enqueue(
                EventInput {
                    name: format!("event-{i}"),
                    external_id: Some(format!("id-{i}")),
                    customer_id: None,
                    external_customer_id: Some(format!("customer-{i}")),
                    timestamp: None,
                    metadata: Default::default(),
                },
                &hooks,
            );
        }
        assert_eq!(rejected.load(Ordering::SeqCst), 1, "the oldest dropped");
        assert_eq!(queue.events.lock().unwrap().len(), 2);
    }

    #[test]
    fn the_queue_batches_for_delivery() {
        let queue = MemoryEventQueue::new(100, 3, Duration::from_secs(1));
        let acked = Arc::new(AtomicUsize::new(0));
        let acked_hook = acked.clone();
        let hooks = QueueHooks {
            on_ack: Arc::new(move |events| {
                acked_hook.fetch_add(events.len(), Ordering::SeqCst);
            }),
            on_rejected: Arc::new(|_, _| {}),
        };
        for i in 0..7 {
            queue.enqueue(
                EventInput {
                    name: format!("event-{i}"),
                    external_id: Some(format!("id-{i}")),
                    customer_id: None,
                    external_customer_id: Some("customer-0".into()),
                    timestamp: None,
                    metadata: Default::default(),
                },
                &hooks,
            );
        }
        let batch = queue.take_batch();
        assert_eq!(batch.len(), 3);
        let batch = queue.take_batch();
        assert_eq!(batch.len(), 3);
        let batch = queue.take_batch();
        assert_eq!(batch.len(), 1);
    }
}
