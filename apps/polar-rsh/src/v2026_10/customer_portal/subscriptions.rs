//! Operations and data types for the `subscriptions` resource.
//!
//! The entry point is [`CustomerPortalSubscriptions`], reached through the
//! accessors on [`PolarClient`](super::super::client::PolarClient), for example
//! `client.customer_portal().subscriptions().cancel()`.
//!
//! # Operations
//!
//! - [`cancel`](cancel) — Cancel a subscription of the authenticated customer.
//! - [`get`](get) — Get a subscription for the authenticated customer.
//! - [`list`](list) — List subscriptions of the authenticated customer.
//! - [`update`](update) — Update a subscription of the authenticated customer.
pub mod cancel;
pub mod get;
pub mod list;
pub mod update;
pub use self::{cancel::*, get::*, list::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerPortalSubscriptions<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerPortalSubscriptions<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Cancel a subscription of the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:write`
    pub fn cancel(
        &self,
        id: crate::v2026_10::common::ids::SubscriptionId,
    ) -> crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsCancel<
        'a,
        ClientService,
    > {
        crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsCancel {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a subscription for the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// **Token subjects**: `Customer` `Member`
    pub fn get(
        &self,
        id: crate::v2026_10::common::ids::SubscriptionId,
    ) -> crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsGet<
        'a,
        ClientService,
    > {
        crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsGet {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// List subscriptions of the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// **Token subjects**: `Customer` `Member`
    pub fn list(
        &self,
    ) -> crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsList<
        'a,
        ClientService,
    > {
        crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsList {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update a subscription of the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:write`
    pub fn update(
        &self,
        id: crate::v2026_10::common::ids::SubscriptionId,
        payload: crate::v2026_10::subscriptions::unions::CustomerSubscriptionUpdate,
    ) -> crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsUpdate<
        'a,
        ClientService,
    > {
        crate::v2026_10::customer_portal::subscriptions::CustomerPortalSubscriptionsUpdate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
