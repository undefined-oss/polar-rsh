//! Operations and data types for the `customer_meters` resource.
//!
//! The entry point is [`CustomerMeters`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.customer_meters().get()`.
//!
//! # Operations
//!
//! - [`get`](get) — Get a customer meter by ID.
//! - [`list`](list) — List customer meters.
pub mod enums;
pub mod get;
pub mod list;
pub mod types;
pub use self::{get::*, list::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerMeters<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerMeters<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Get a customer meter by ID.
    ///
    /// **Scopes**: `customer_meters:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_04::common::ids::CustomerMeterId,
    ) -> crate::v2026_04::customer_meters::CustomerMetersGet<'a, ClientService> {
        crate::v2026_04::customer_meters::CustomerMetersGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List customer meters.
    ///
    /// **Scopes**: `customer_meters:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::customer_meters::CustomerMetersList<'a, ClientService> {
        crate::v2026_04::customer_meters::CustomerMetersList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }
}
