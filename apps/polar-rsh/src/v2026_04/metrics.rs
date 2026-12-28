//! Operations and data types for the `metrics` resource.
//!
//! The entry point is [`MetricsResource`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.metrics().get()`.
//!
//! # Operations
//!
//! - [`get`](get) — Get metrics about your orders and subscriptions.
//! - [`limits`](limits) — Get the interval limits for the metrics endpoint.
pub mod enums;
pub mod get;
pub mod limits;
pub mod types;
pub mod unions;
pub use self::{get::*, limits::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct MetricsResource<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> MetricsResource<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Get metrics about your orders and subscriptions.
    ///
    /// Currency values are output in cents.
    ///
    /// **Scopes**: `metrics:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        params: crate::v2026_04::metrics::MetricsGetParams,
    ) -> crate::v2026_04::metrics::MetricsGet<'a, ClientService> {
        crate::v2026_04::metrics::MetricsGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params,
        }
    }

    /// Get the interval limits for the metrics endpoint.
    ///
    /// **Scopes**: `metrics:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn limits(&self) -> crate::v2026_04::metrics::MetricsLimitsOperation<'a, ClientService> {
        crate::v2026_04::metrics::MetricsLimitsOperation {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
        }
    }
}
