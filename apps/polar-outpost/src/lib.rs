//! Offline benefit-grants and meter tracking against Polar, for
//! [`polar-rsh`]: reduce events locally in Redis, pull snapshots and benefit
//! grants from Polar, and keep reads available through Polar outages.
//!
//! This crate is Polar's Outpost client ported from the upstream Python and
//! TypeScript SDKs: the same Redis key scheme, the same shared Lua scripts,
//! the same error messages, and the same wire routes, sent with the headers
//! of the [`polar_rsh::v2026_10`] API version the client imports. Every
//! request rides a caller-supplied Tower transport, the same shape the
//! generated SDK's client sends through; [`ReqwestTransport`] is a ready
//! one.
//!
//! The crate is a workspace tool, not a published library: polar-rsh keeps
//! its published feature surface, and this crate carries the Redis and
//! reqwest dependencies the client needs.
//!
//! ```no_run
//! use polar_outpost::{Outpost, ReqwestTransport};
//! use polar_rsh::v2026_10::client::AccessToken;
//! use url::Url;
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let mut outpost = Outpost::builder(AccessToken::try_new("polar_oat_000")?)
//!     .base_url(Url::parse("http://127.0.0.1:8000")?)
//!     .build_with(ReqwestTransport::new()?, "redis://127.0.0.1:6379/0")?;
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

mod client;
mod errors;
mod event;
mod reducer;
mod scripts;
mod state;
mod transport;

pub use client::{BenefitQuery, CustomerMeter, GrantedBenefit, MeterQuery, Outpost};
pub use errors::OutpostError;
pub use event::EventInput;
pub use reducer::{Filter, FilterClause, Reducer, ReducerKind, ReducerMeter, hash_unique_value};
pub use state::ReducerState;
pub use transport::ReqwestTransport;

/// The Redis key prefix every version of the key scheme carries: keys hold
/// the organization after it, so organizations can share a Redis.
pub(crate) const KEY_VERSION: &str = "outpost:v1";
/// The reset count of a state whose snapshot Polar did not confirm.
pub(crate) const UNCONFIRMED: i64 = -1;

pub(crate) const TIMEOUT: f64 = 5.0;
pub(crate) const SNAPSHOT_TIMEOUT: f64 = 5.0;
pub(crate) const CONFIRM_TIMEOUT: f64 = 2.0;
pub(crate) const CONFIRM_BATCH: usize = 1000;
pub(crate) const POLL_INTERVAL: f64 = 0.025;
pub(crate) const PULL_INTERVAL: f64 = 30.0;
pub(crate) const PULL_LOCK_TTL: f64 = 10.0;
pub(crate) const PULL_RETRY_DELAY: f64 = 1.0;
pub(crate) const MAX_PULL_RETRY_DELAY: f64 = 30.0;
pub(crate) const PULL_LIMIT: i64 = 500;
pub(crate) const PULL_CONCURRENCY: usize = 16;
pub(crate) const SNAPSHOT_BATCH: i64 = 500;
pub(crate) const FETCH_BATCH_WINDOW: f64 = 0.01;
pub(crate) const FETCH_CONCURRENCY: usize = 3;
pub(crate) const FETCH_RETRY_DELAY: f64 = 0.1;
pub(crate) const PULL_CHECK_INTERVAL: f64 = 1.0;
