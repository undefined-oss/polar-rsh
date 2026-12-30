//! Rust SDK for Polar.
//!
//! Enable an API version feature to use its namespace, such as
//! `polar_rsh::v2026_04` or `polar_rsh::v2026_10`. Multiple versions can
//! coexist. No API version is enabled by default.
//!
//! The `presence` feature exposes `polar_rsh::presence_rs` and
//! `polar_rsh::Presence` independently of an API version. It is also enabled
//! automatically by every API version feature.
//!
//! The `outpost` feature exposes `polar_rsh::outpost` — Polar's offline
//! benefit-grants and meter tracking client — independently of an API
//! version; `outpost-reqwest` adds its ready-made reqwest transport.

// docs.rs builds with `--cfg docsrs` and all features enabled; the
// per-feature badges rely on the unstable `doc_cfg` feature.
#![cfg_attr(docsrs, feature(doc_cfg))]

#[cfg(feature = "presence")]
#[cfg_attr(docsrs, doc(cfg(feature = "presence")))]
pub use presence_rs::{self, Presence};

#[cfg(feature = "metering")]
#[cfg_attr(docsrs, doc(cfg(feature = "metering")))]
pub mod metering;

#[cfg(feature = "outpost")]
#[cfg_attr(docsrs, doc(cfg(feature = "outpost")))]
pub mod outpost;

mod versions;
// The module deliberately exports nothing when no API features are enabled.
#[allow(unused_imports)]
pub use versions::*;
