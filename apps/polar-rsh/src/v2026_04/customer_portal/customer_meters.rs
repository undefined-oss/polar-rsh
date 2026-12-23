//! Operations and data types for the `customer_meters` resource.
//!
//! The entry point is [`CustomerPortalCustomerMeters`], reached through the
//! accessors on [`PolarClient`](super::super::client::PolarClient), for example
//! `client.customer_portal().customer_meters().get()`.
//!
//! # Operations
//!
//! - [`get`](get) — Get a meter by ID for the authenticated customer.
//! - [`list`](list) — List meters of the authenticated customer.
pub mod get;
pub mod list;
pub use self::{get::*, list::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerPortalCustomerMeters<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerPortalCustomerMeters<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Get a meter by ID for the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// **Token subjects**: `Customer` `Member`
    pub fn get(
        &self,
        id: crate::v2026_04::common::ids::MeterId,
    ) -> crate::v2026_04::customer_portal::customer_meters::CustomerPortalCustomerMetersGet<
        'a,
        ClientService,
    > {
        crate::v2026_04::customer_portal::customer_meters::CustomerPortalCustomerMetersGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List meters of the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// **Token subjects**: `Customer` `Member`
    pub fn list(
        &self,
    ) -> crate::v2026_04::customer_portal::customer_meters::CustomerPortalCustomerMetersList<
        'a,
        ClientService,
    > {
        crate::v2026_04::customer_portal::customer_meters::CustomerPortalCustomerMetersList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }
}
