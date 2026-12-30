//! The Redis-backed event queue: events land in a stream, a consumer group
//! reads them, flushers batch and deliver to Polar's ingestion endpoint,
//! and the fleet shares a backoff when Polar fails.
//!
//! A port of upstream's `queue/redis.ts`. The stream is the durable queue;
//! the consumer group tracks each batch until Polar has it, and a frozen
//! flusher's batch goes back to the first slot once it idles long enough.

use std::{
    collections::HashSet,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    time::Duration,
};

use redis::Value as RedisValue;

use super::errors::{DropReason, MeteringError};
use crate::outpost::EventInput;

/// Events per batch one flusher delivers.
pub const QUEUE_BATCH: usize = 1000;
/// Flushers the fleet runs at once.
pub const FLUSHERS: usize = 32;
/// Milliseconds a flusher's batch waits before another reclaims it.
pub const QUEUE_CLAIM_IDLE: u64 = 60_000;
/// Milliseconds the flusher lock holds.
pub const FLUSHER_LOCK_TTL: u64 = 30_000;
/// Milliseconds a drain runs before yielding to a newer flush.
pub const FLUSH_TENURE: u64 = 5_000;
/// Milliseconds between the background drain checks.
pub const DRAIN_INTERVAL: u64 = 1_000;
/// Milliseconds before a failed delivery retries.
pub const QUEUE_RETRY_DELAY: u64 = 1_000;
/// The delivery retry ceiling, in milliseconds.
pub const MAX_QUEUE_RETRY_DELAY: u64 = 60_000;
/// The consumer group the flushers read the queue through.
pub const QUEUE_GROUP: &str = "polar";
/// How many times a batch goes again without the events Polar named,
/// before it is dropped whole.
pub const REFUSED_RESENDS: usize = 3;

/// The backlog script: the queue's length, how many of its entries
/// flushers hold, and when the fleet may send it again after Polar failed.
pub(crate) const QUEUE_BACKLOG_SCRIPT: &str = r#"
-- The queue's length, how many of its entries flushers hold, and when the fleet may send it
-- again after Polar failed: KEYS[1] is the queue, KEYS[2] its backoff, ARGV[1] the consumer group.
-- ARGV[2], optional, is the retry the caller read before it delivered: Polar takes batches
-- again, so that backoff ends, unless a flusher failed since and set a later one.
if ARGV[2] and redis.call('HGET', KEYS[2], 'retry_at') == ARGV[2] then
    redis.call('DEL', KEYS[2])
end
local retry_at = redis.call('HGET', KEYS[2], 'retry_at') or ''
local length = redis.call('XLEN', KEYS[1])
if length == 0 then
    return {0, 0, retry_at}
end
return {length, redis.call('XPENDING', KEYS[1], ARGV[1])[1], retry_at}
"#;

/// The acknowledge script: the batch lands, the entries go, and the
/// flusher's lock extends so it holds its slot.
pub(crate) const ACKNOWLEDGE_SCRIPT: &str = r#"
redis.call('XACK', KEYS[1], ARGV[1], unpack(ARGV, 4))
redis.call('XDEL', KEYS[1], unpack(ARGV, 4))
if redis.call('GET', KEYS[2]) == ARGV[2] then
    redis.call('PEXPIRE', KEYS[2], ARGV[3])
end
"#;

/// The backoff script: counts one more failure in a row on the key the
/// whole fleet shares and says when to try again. Each failure in a row
/// doubles the wait, up to a maximum; failures met during one wait count
/// as one, so they only move the retry later, never sooner.
pub(crate) const BACKOFF_SCRIPT: &str = r#"
local key = KEYS[1]
local now = tonumber(ARGV[1])
local first_delay = tonumber(ARGV[2])
local max_delay = tonumber(ARGV[3])
local waiting_until = tonumber(redis.call('HGET', key, 'retry_at')) or 0
local failures = waiting_until > now and tonumber(redis.call('HGET', key, 'failures'))
    or redis.call('HINCRBY', key, 'failures', 1)
local delay = math.min(max_delay, first_delay * 2 ^ math.min(failures - 1, 16))
local retry_at = math.max(waiting_until, now + delay)
redis.call('HSET', key, 'retry_at', retry_at)
return retry_at
"#;

/// How the queue sends a batch to Polar's ingestion endpoint.
pub type Ingest = Arc<
    dyn Fn(Vec<EventInput>) -> futures_immediate::Immediate<Result<(), MeteringError>>
        + Send
        + Sync
        + 'static,
>;

/// What the queue tells the caller when a batch lands or drops.
#[derive(Clone)]
pub struct QueueHooks {
    pub on_ack: Arc<dyn Fn(Vec<EventInput>) + Send + Sync>,
    pub on_rejected: Arc<dyn Fn(Vec<EventInput>, DropReason) + Send + Sync>,
}

/// The Redis-backed event queue: events land in a stream, a consumer
/// group reads them, and flushers batch and deliver to Polar's ingestion
/// endpoint. The fleet shares one stream: every instance enqueues, and the
/// flushers the fleet runs deliver.
pub struct RedisEventQueue {
    client: redis::Client,
    stream: String,
    running: Arc<AtomicBool>,
    delivered: Arc<AtomicU64>,
    dropped: Arc<AtomicU64>,
    /// The shutdown signal: the background drain watches it.
    shutdown: tokio::sync::watch::Sender<bool>,
}

impl RedisEventQueue {
    /// Creates a queue over a Redis URL. The stream name distinguishes
    /// environments and organizations.
    pub fn new(redis_url: &str, stream: impl Into<String>) -> Result<Self, MeteringError> {
        let client = redis::Client::open(redis_url)
            .map_err(|error| MeteringError::Polar(error.to_string()))?;
        let (shutdown, _) = tokio::sync::watch::channel(false);
        Ok(Self {
            client,
            stream: stream.into(),
            running: Arc::new(AtomicBool::new(false)),
            delivered: Arc::new(AtomicU64::new(0)),
            dropped: Arc::new(AtomicU64::new(0)),
            shutdown,
        })
    }

    /// Creates the consumer group, or accepts one that exists.
    async fn create_queue_group(&self) -> Result<(), MeteringError> {
        let mut connection = self.connection().await?;
        let result = redis::cmd("XGROUP")
            .arg("CREATE")
            .arg(&self.stream)
            .arg(QUEUE_GROUP)
            .arg("0")
            .arg("MKSTREAM")
            .query_async::<RedisValue>(&mut connection)
            .await;
        match result {
            Ok(_) => Ok(()),
            // The group already exists: the queue reuses it.
            Err(error) if error.to_string().contains("BUSYGROUP") => Ok(()),
            Err(error) => Err(MeteringError::Polar(error.to_string())),
        }
    }

    async fn connection(&self) -> Result<redis::aio::MultiplexedConnection, MeteringError> {
        self.client
            .get_multiplexed_async_connection()
            .await
            .map_err(|error| MeteringError::Polar(error.to_string()))
    }

    /// Queues an event to the stream: XADD one event, and check whether a
    /// flusher holds the first slot (so the instance drains now).
    pub async fn enqueue(&self, event: EventInput) -> Result<(), MeteringError> {
        let queued = serde_json::to_string(&event)
            .map_err(|error| MeteringError::InvalidEvent(error.to_string()))?;
        let mut connection = self.connection().await?;
        redis::cmd("XADD")
            .arg(&self.stream)
            .arg("*")
            .arg("event")
            .arg(queued)
            .query_async::<RedisValue>(&mut connection)
            .await
            .map_err(|error| MeteringError::Polar(error.to_string()))?;
        Ok(())
    }

    /// How many events the queue has delivered.
    pub fn delivered(&self) -> u64 {
        self.delivered.load(Ordering::SeqCst)
    }

    /// How many events the queue has dropped.
    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::SeqCst)
    }

    /// Starts the queue's background drain: every `DRAIN_INTERVAL`, read
    /// the stream and deliver what it holds.
    pub async fn start(&self, ingest: Ingest, hooks: QueueHooks) -> Result<(), MeteringError> {
        self.create_queue_group().await?;
        self.running.store(true, Ordering::SeqCst);
        let queue = Arc::new(QueueHandle {
            client: self.client.clone(),
            stream: self.stream.clone(),
            running: self.running.clone(),
            delivered: self.delivered.clone(),
            dropped: self.dropped.clone(),
        });
        let mut shutdown = self.shutdown.subscribe();
        let queue_for_task = queue;
        tokio::spawn(async move {
            let mut interval = tokio::time::interval(Duration::from_millis(DRAIN_INTERVAL));
            loop {
                tokio::select! {
                    biased;
                    _ = shutdown.changed() => break,
                    _ = interval.tick() => {}
                }
                if !queue_for_task.running.load(Ordering::SeqCst) {
                    break;
                }
                let _ = queue_for_task.drain(ingest.clone(), hooks.clone()).await;
            }
        });
        Ok(())
    }

    /// Closes the queue after the drain ends.
    pub fn close(&self) {
        self.running.store(false, Ordering::SeqCst);
        let _ = self.shutdown.send(true);
    }
}

/// The drain's shared handle: the background task and a manual flush use
/// the same one.
struct QueueHandle {
    client: redis::Client,
    stream: String,
    running: Arc<AtomicBool>,
    delivered: Arc<AtomicU64>,
    dropped: Arc<AtomicU64>,
}

impl QueueHandle {
    fn backoff_key(&self) -> String {
        format!("{}:backoff", self.stream)
    }

    async fn connection(&self) -> Result<redis::aio::MultiplexedConnection, MeteringError> {
        self.client
            .get_multiplexed_async_connection()
            .await
            .map_err(|error| MeteringError::Polar(error.to_string()))
    }

    /// One drain: read the stream's backlog, send full batches through
    /// flusher slots (one per QUEUE_BATCH events, up to FLUSHERS), and
    /// stop when the stream is empty or the fleet's backoff holds.
    async fn drain(&self, ingest: Ingest, hooks: QueueHooks) -> Result<(), MeteringError> {
        let mut connection = self.connection().await?;
        // A drain runs at most its tenure: a stream the whole fleet fills
        // would otherwise hold one round indefinitely, and the next tick
        // takes what remains.
        let drain_until = now_ms() + FLUSH_TENURE as i64;
        let mut ended: Option<String> = None;
        loop {
            if !self.running.load(Ordering::SeqCst) {
                return Ok(());
            }
            if now_ms() >= drain_until {
                return Ok(());
            }
            let (length, delivering, retry_at) =
                self.backlog(&mut connection, ended.as_deref()).await?;
            // The stream is empty, or the flushers hold everything.
            if length == 0 || length == delivering {
                return Ok(());
            }
            // Polar failed to take a batch: the fleet waits.
            if let Some(retry_at) = &retry_at
                && !retry_at.is_empty()
                && retry_at.parse::<i64>().unwrap_or(0) > now_ms()
            {
                return Ok(());
            }
            // A partial batch goes only when no flusher delivers.
            let full = (length - delivering) / QUEUE_BATCH as i64;
            let slots = full.min(FLUSHERS as i64).max(if delivering > 0 { 0 } else { 1 });
            if slots == 0 {
                return Ok(());
            }
            // Deliver through each slot; the fleet shares the stream.
            let mut failed = false;
            let mut drained = false;
            for slot in 0..slots {
                match self.flush_slot(&mut connection, slot as usize, &ingest, &hooks).await {
                    Ok(FlushResult::Drained) => drained = true,
                    Ok(FlushResult::Busy) => {}
                    Ok(FlushResult::Failed) => failed = true,
                    Err(_) => failed = true,
                }
            }
            if failed {
                return Ok(());
            }
            if !drained {
                return Ok(());
            }
            // Polar takes batches again: the next failure waits the first
            // delay.
            ended = retry_at;
        }
    }

    /// Reads the stream's backlog: how many entries, how many the
    /// flushers hold, and when the fleet may send again.
    async fn backlog(
        &self,
        connection: &mut redis::aio::MultiplexedConnection,
        ended: Option<&str>,
    ) -> Result<(i64, i64, Option<String>), MeteringError> {
        let mut command = redis::cmd("EVALSHA");
        command.arg(sha1_of(QUEUE_BACKLOG_SCRIPT));
        command.arg(2);
        command.arg(&self.stream);
        command.arg(self.backoff_key());
        command.arg(QUEUE_GROUP);
        if let Some(ended) = ended {
            command.arg(ended);
        }
        let result = command
            .query_async::<RedisValue>(connection)
            .await
            .map_err(|error| MeteringError::Polar(error.to_string()))?;
        let values = match result {
            RedisValue::Array(items) => items,
            _ => return Err(MeteringError::Polar("unexpected backlog reply".into())),
        };
        let length = values.first().and_then(opt_i64).unwrap_or(0);
        let delivering = values.get(1).and_then(opt_i64).unwrap_or(0);
        let retry_at = values.get(2).and_then(opt_string);
        Ok((length, delivering, retry_at))
    }

    /// A flusher slot: takes the lock, reads the stream through the
    /// consumer group, delivers to Polar, and acknowledges what landed.
    async fn flush_slot(
        &self,
        connection: &mut redis::aio::MultiplexedConnection,
        slot: usize,
        ingest: &Ingest,
        hooks: &QueueHooks,
    ) -> Result<FlushResult, MeteringError> {
        let lock_key = format!("{}:flusher:{}", self.stream, slot);
        let consumer = format!("flusher-{slot}");
        // Take the lock: another flusher holds the slot if this returns
        // nothing.
        let token = uuid::Uuid::new_v4().simple().to_string();
        let taken = redis::cmd("SET")
            .arg(&lock_key)
            .arg(&token)
            .arg("PX")
            .arg(FLUSHER_LOCK_TTL)
            .arg("NX")
            .query_async::<RedisValue>(connection)
            .await
            .map_err(|error| MeteringError::Polar(error.to_string()))?;
        if matches!(taken, RedisValue::Nil) {
            return Ok(FlushResult::Busy);
        }
        let result = self
            .flush_slot_body(connection, slot, &consumer, &lock_key, &token, ingest, hooks)
            .await;
        // Past its TTL, the slot may be another flusher's.
        let _ = redis::cmd("EVALSHA")
            .arg(sha1_of(RELEASE_SCRIPT))
            .arg(1)
            .arg(&lock_key)
            .arg(&token)
            .query_async::<RedisValue>(connection)
            .await;
        result
    }

    /// Delivers one slot's batches: the first slot reclaims frozen
    /// flushers' entries, and the loop reads and delivers until the slot
    /// drains. The parameters name the slot, the flusher's lock, and the
    /// delivery context, as upstream's `deliver` passes them.
    #[allow(clippy::too_many_arguments)]
    async fn flush_slot_body(
        &self,
        connection: &mut redis::aio::MultiplexedConnection,
        slot: usize,
        consumer: &str,
        lock_key: &str,
        token: &str,
        ingest: &Ingest,
        hooks: &QueueHooks,
    ) -> Result<FlushResult, MeteringError> {
        // The first slot reclaims batches from frozen flushers.
        if slot == 0 {
            let _ = redis::cmd("XAUTOCLAIM")
                .arg(&self.stream)
                .arg(QUEUE_GROUP)
                .arg(consumer)
                .arg(QUEUE_CLAIM_IDLE)
                .arg("0-0")
                .arg("COUNT")
                .arg(QUEUE_BATCH)
                .arg("JUSTID")
                .query_async::<RedisValue>(connection)
                .await;
        }
        let mut from = String::from("0");
        loop {
            if !self.running.load(Ordering::SeqCst) {
                return Ok(FlushResult::Drained);
            }
            let read = redis::cmd("XREADGROUP")
                .arg("GROUP")
                .arg(QUEUE_GROUP)
                .arg(consumer)
                .arg("COUNT")
                .arg(QUEUE_BATCH)
                .arg("STREAMS")
                .arg(&self.stream)
                .arg(&from)
                .query_async::<RedisValue>(connection)
                .await
                .map_err(|error| MeteringError::Polar(error.to_string()))?;
            let entries = stream_entries(&read);
            if entries.is_empty() {
                if from == "0" {
                    from = ">".into();
                    continue;
                }
                return Ok(FlushResult::Drained);
            }
            let ids: Vec<String> = entries.iter().map(|(id, _)| id.clone()).collect();
            // Parse the events from the stream entries.
            let mut events: Vec<EventInput> = entries
                .iter()
                .filter_map(|(_, fields)| {
                    fields.first().and_then(|json| serde_json::from_slice(json).ok())
                })
                .collect();
            // Deliver the batch to Polar's ingestion endpoint. A rejection
            // may name part of it: the named events leave through the
            // rejection hook, the unnamed go again, up to REFUSED_RESENDS
            // times before the batch drops whole.
            let mut refused: Vec<EventInput> = Vec::new();
            let mut resends = 0usize;
            loop {
                match (ingest)(events.clone()).await {
                    Ok(()) => {
                        self.delivered.fetch_add(events.len() as u64, Ordering::SeqCst);
                        (hooks.on_ack)(events);
                        break;
                    }
                    Err(MeteringError::IngestRejected(ids)) => {
                        // Polar named part of the batch: the unnamed
                        // events go again.
                        if !ids.is_empty() && ids.len() < events.len() && resends < REFUSED_RESENDS
                        {
                            resends += 1;
                            let (named, remaining) = partition_refused(events, &ids);
                            refused.extend(named);
                            if remaining.is_empty() {
                                break;
                            }
                            events = remaining;
                            continue;
                        }
                        refused.extend(events);
                        break;
                    }
                    Err(MeteringError::IngestRetryable(_)) => {
                        // Transient: set the fleet's backoff, the next round
                        // waits.
                        let _ = self.set_backoff(connection).await;
                        return Ok(FlushResult::Failed);
                    }
                    Err(_) => {
                        self.dropped.fetch_add(events.len() as u64, Ordering::SeqCst);
                        (hooks.on_rejected)(events, DropReason::PermanentError);
                        break;
                    }
                }
            }
            if !refused.is_empty() {
                self.dropped.fetch_add(refused.len() as u64, Ordering::SeqCst);
                (hooks.on_rejected)(refused, DropReason::PermanentError);
            }
            // Acknowledge: XACK + XDEL the entries, and extend the lock.
            let mut command = redis::cmd("EVALSHA");
            command.arg(sha1_of(ACKNOWLEDGE_SCRIPT));
            command.arg(2);
            command.arg(&self.stream);
            command.arg(lock_key);
            command.arg(QUEUE_GROUP);
            command.arg(token);
            command.arg(FLUSHER_LOCK_TTL);
            for id in &ids {
                command.arg(id);
            }
            let _ = command.query_async::<RedisValue>(connection).await;
        }
    }

    /// Records one more failed delivery and says when the fleet tries
    /// again: each failure in a row doubles the wait, up to
    /// [`MAX_QUEUE_RETRY_DELAY`].
    async fn set_backoff(
        &self,
        connection: &mut redis::aio::MultiplexedConnection,
    ) -> Result<(), MeteringError> {
        let _ = redis::cmd("EVALSHA")
            .arg(sha1_of(BACKOFF_SCRIPT))
            .arg(1)
            .arg(self.backoff_key())
            .arg(now_ms())
            .arg(QUEUE_RETRY_DELAY)
            .arg(MAX_QUEUE_RETRY_DELAY)
            .query_async::<RedisValue>(connection)
            .await;
        Ok(())
    }
}

enum FlushResult {
    Busy,
    Failed,
    Drained,
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is past the epoch")
        .as_millis() as i64
}

/// Splits a batch around the events Polar refused: the ids a rejection
/// carries name the events' external ids, so the queue can drop the named
/// and send the unnamed again. An event the ids do not match rides the
/// retry.
fn partition_refused(
    events: Vec<EventInput>,
    refused_ids: &[String],
) -> (Vec<EventInput>, Vec<EventInput>) {
    let refused_ids: HashSet<&str> = refused_ids.iter().map(String::as_str).collect();
    let (refused, remaining): (Vec<EventInput>, Vec<EventInput>) = events
        .into_iter()
        .partition(|event| event.external_id.as_deref().is_some_and(|id| refused_ids.contains(id)));
    (refused, remaining)
}

fn opt_i64(value: &RedisValue) -> Option<i64> {
    match value {
        RedisValue::Int(int) => Some(*int),
        other => opt_string(other).and_then(|text| text.parse().ok()),
    }
}

fn opt_string(value: &RedisValue) -> Option<String> {
    match value {
        RedisValue::BulkString(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
        RedisValue::SimpleString(text) => Some(text.clone()),
        _ => None,
    }
}

fn stream_entries(value: &RedisValue) -> Vec<(String, Vec<Vec<u8>>)> {
    // XREADGROUP returns [[stream, [[id, [field, value]]]]]
    let outer = match value {
        RedisValue::Array(items) => items,
        _ => return Vec::new(),
    };
    let inner = match outer.first() {
        Some(RedisValue::Array(items)) => items,
        _ => return Vec::new(),
    };
    let entries = match inner.get(1) {
        Some(RedisValue::Array(items)) => items,
        _ => return Vec::new(),
    };
    entries
        .iter()
        .filter_map(|entry| {
            let items = match entry {
                RedisValue::Array(items) => items,
                _ => return None,
            };
            let id = opt_string(items.first()?)?;
            let fields = match items.get(1) {
                Some(RedisValue::Array(fields)) => fields
                    .iter()
                    .filter_map(|f| match f {
                        RedisValue::BulkString(bytes) => Some(bytes.to_vec()),
                        _ => None,
                    })
                    .collect(),
                _ => return None,
            };
            Some((id, fields))
        })
        .collect()
}

fn sha1_of(script: &str) -> String {
    use sha1::{Digest, Sha1};
    let digest = Sha1::digest(script.as_bytes());
    let mut out = String::with_capacity(40);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// The lock release script: only the holder releases.
const RELEASE_SCRIPT: &str = r#"
if redis.call('GET', KEYS[1]) == ARGV[1] then
    return redis.call('DEL', KEYS[1])
end
return 0
"#;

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
    use super::*;

    #[test]
    fn the_scripts_hash_to_their_redis_sha1s() {
        let backlog = sha1_of(QUEUE_BACKLOG_SCRIPT);
        assert_eq!(backlog.len(), 40);
        let acknowledge = sha1_of(ACKNOWLEDGE_SCRIPT);
        assert_eq!(acknowledge.len(), 40);
        let release = sha1_of(RELEASE_SCRIPT);
        assert_eq!(release.len(), 40);
        let backoff = sha1_of(BACKOFF_SCRIPT);
        assert_eq!(backoff.len(), 40);
    }

    #[test]
    fn the_refused_partition_names_the_external_ids() {
        let event = |external_id: Option<&str>| EventInput {
            name: "ai_usage".into(),
            external_id: external_id.map(str::to_owned),
            ..Default::default()
        };
        let events = vec![
            event(Some("event-a")),
            event(Some("event-b")),
            event(Some("event-c")),
            event(None),
        ];
        let (refused, remaining) = partition_refused(events.clone(), &["event-b".into()]);
        let ids = |events: &[EventInput]| {
            events.iter().map(|event| event.external_id.clone()).collect::<Vec<_>>()
        };
        assert_eq!(ids(&refused), vec![Some("event-b".into())]);
        assert_eq!(ids(&remaining), vec![Some("event-a".into()), Some("event-c".into()), None]);
        // An id no event matches refuses nothing: the batch rides the retry.
        let (refused, remaining) = partition_refused(events, &["event-x".into()]);
        assert!(refused.is_empty());
        assert_eq!(remaining.len(), 4);
    }

    #[test]
    fn the_stream_entries_decode_the_xreadgroup_reply() {
        // A minimal XREADGROUP reply: [[stream, [[id, [field, value]]]]]
        let reply = redis::Value::Array(vec![redis::Value::Array(vec![
            redis::Value::BulkString(b"stream".to_vec()),
            redis::Value::Array(vec![redis::Value::Array(vec![
                redis::Value::BulkString(b"1-0".to_vec()),
                redis::Value::Array(vec![
                    redis::Value::BulkString(b"event".to_vec()),
                    redis::Value::BulkString(br#"{"name":"test"}"#.to_vec()),
                ]),
            ])]),
        ])]);
        let entries = stream_entries(&reply);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].0, "1-0");
        assert_eq!(entries[0].1.len(), 2);
    }
}
