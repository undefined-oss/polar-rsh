//! Offline benefit-grants and meter tracking against Polar: reduce events
//! locally in Redis, pull snapshots and benefit grants from Polar, and keep
//! reads available through Polar outages.
//!
//! This module is Polar's Outpost client ported from the upstream Python and
//! TypeScript SDKs: the same Redis key scheme, the same shared Lua scripts,
//! the same error messages, and the same wire routes. It rides Polar's own
//! `/v1/outpost/...` routes, so it needs no API version feature — requests
//! name [`POLAR_VERSION`] unless the builder overrides it. Every request
//! rides a caller-supplied Tower transport, the same shape the generated
//! SDK's clients send through; [`ReqwestTransport`] is a ready one, behind
//! the `outpost-reqwest` feature.
//!
//! ```no_run
//! use bytes::Bytes;
//! use http_body_util::Full;
//! use polar_rsh::outpost::{AccessToken, Outpost, RequestBody};
//! use tower::util::service_fn;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! // Bring your own transport; the `outpost-reqwest` feature ships a
//! // ready-made one over reqwest.
//! let transport = service_fn(|_: http::Request<RequestBody>| async {
//!     Ok::<_, std::convert::Infallible>(http::Response::new(Full::<Bytes>::default()))
//! });
//! let mut outpost = Outpost::builder(AccessToken::try_new("polar_oat_000")?)
//!     .base_url(url::Url::parse("http://127.0.0.1:8000")?)
//!     .build_with(transport, "redis://127.0.0.1:6379/0")?;
//! outpost.start().await?;
//! outpost.close().await;
//! # Ok(())
//! # }
//! ```
//!
//! Outpost is offline-first: `track` writes only to Redis, and reads answer
//! from Redis plus Polar's snapshots. Events Polar has not confirmed stay
//! pending, snapshot applications confirm them first, and every client
//! sharing the Redis agrees on the totals. Polar's cross-language scenario
//! harness passes against this client through the `rust_client` adapter
//! binary's stdio JSON contract.
//!
//! The module's internals — how the files connect, the flows, and the
//! direction for pluggable state backends — are documented in
//! `ARCHITECTURE.md` and `SCRIPTS.md` alongside this module's sources
//! (workspace-local, not published), and the Lua scripts' meaning
//! upstream in `sdk/generator/redis`.

mod apply;
mod client;
mod endpoint;
mod errors;
mod event;
mod pull;
mod read;
mod redis;
mod reducer;
mod scripts;
mod shared;
mod state;
mod telemetry;
mod token;
#[cfg(feature = "usage-tracking-reqwest")]
mod transport;
mod wire;

pub use client::{Outpost, OutpostBuilder};
pub use errors::OutpostError;
pub use event::EventInput;
pub use reducer::{Filter, FilterClause, Reducer, ReducerKind, ReducerMeter, hash_unique_value};
pub use state::ReducerState;
pub use token::{AccessToken, AccessTokenValidationError, POLAR_VERSION};
#[cfg(feature = "usage-tracking-reqwest")]
pub use transport::ReqwestTransport;
pub use wire::{BenefitQuery, CustomerMeter, GrantedBenefit, MeterQuery};

/// The body type every Outpost transport carries: the same shape the
/// generated polar-rsh client sends.
pub type RequestBody = http_body_util::Full<bytes::Bytes>;

/// The Redis key prefix every version of the key scheme carries: keys hold
/// the organization after it, so organizations can share a Redis.
pub(crate) const KEY_VERSION: &str = "outpost:v1";
/// The reset count of a state whose snapshot Polar did not confirm.
pub(crate) const UNCONFIRMED: i64 = -1;

/// Seconds: the Redis connection deadline, the cold lock's TTL, and a lock
/// wait's ceiling.
pub(crate) const TIMEOUT: u64 = 5;
/// Seconds a read or a stale-pull wait gives a snapshot to arrive.
pub(crate) const SNAPSHOT_TIMEOUT: u64 = 5;
/// Seconds a confirm request waits; past it the snapshot applies
/// unconfirmed.
pub(crate) const CONFIRM_TIMEOUT: u64 = 2;
/// Pending ids one confirm request carries.
pub(crate) const CONFIRM_BATCH: usize = 1000;
/// Milliseconds between the polls of the fleet's fetch count.
pub(crate) const POLL_INTERVAL: u64 = 25;
/// Seconds between pulls when the store holds no interval yet.
pub(crate) const PULL_INTERVAL: i64 = 30;
/// Seconds the pull lock holds before another instance may take it.
pub(crate) const PULL_LOCK_TTL: u64 = 10;
/// Seconds before a failed pull retries; the backoff doubles up to the
/// maximum.
pub(crate) const PULL_RETRY_DELAY: u64 = 1;
/// The pull backoff ceiling, in seconds.
pub(crate) const MAX_PULL_RETRY_DELAY: u64 = 30;
/// Snapshots one pulled page carries at most.
pub(crate) const PULL_LIMIT: i64 = 500;
/// Customers whose snapshots apply at once.
pub(crate) const PULL_CONCURRENCY: usize = 16;
/// Cold identities one fetch request carries at most.
pub(crate) const SNAPSHOT_BATCH: i64 = 500;
/// Milliseconds the cold drainer waits for the queue to fill before it
/// takes the lock.
pub(crate) const FETCH_BATCH_WINDOW: u64 = 10;
/// Fetch requests the cold drainer runs at once.
pub(crate) const FETCH_CONCURRENCY: usize = 3;
/// Milliseconds before a failed fetch retries; the delay doubles on each
/// failure.
pub(crate) const FETCH_RETRY_DELAY: u64 = 100;
/// Seconds between the background pull checks.
pub(crate) const PULL_CHECK_INTERVAL: u64 = 1;
/// The environment variable that turns OpenTelemetry reporting off: any
/// value but `0` leaves it on, as upstream defaults it on.
#[cfg(feature = "usage-tracking-telemetry")]
pub(crate) const TELEMETRY_ENV: &str = "POLAR_OUTPOST_TELEMETRY";
/// Exports each Redis telemetry list keeps, the newest.
pub(crate) const TELEMETRY_CAP: usize = 1000;
/// Seconds between the telemetry flushes the background task hands to the
/// shared Redis.
#[cfg(feature = "usage-tracking-telemetry")]
pub(crate) const REPORT_INTERVAL: u64 = 30;
/// Seconds the fleet-wide telemetry relay lock holds.
pub(crate) const RELAY_LOCK_TTL: u64 = 30;
/// A span the trace-id sampling keeps stands for this many without an
/// error or a drift.
#[cfg(feature = "usage-tracking-telemetry")]
pub(crate) const SPAN_SAMPLE_RATE: u128 = 10;
