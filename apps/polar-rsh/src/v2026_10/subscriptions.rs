//! Operations and data types for the `subscriptions` resource.
//!
//! The entry point is [`Subscriptions`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.subscriptions().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a subscription programmatically.
//! - [`get`](get) — Get a subscription by ID.
//! - [`list`](list) — List subscriptions.
//! - [`revoke`](revoke) — Revoke a subscription, i.e cancel immediately.
//! - [`update`](update) — Update a subscription.
pub mod create;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod revoke;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{create::*, get::*, list::*, revoke::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Subscriptions<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Subscriptions<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a subscription programmatically.
    ///
    /// This endpoint only allows to create subscription on free products.
    /// For paid products, use the checkout flow.
    ///
    /// No initial order will be created and no confirmation email will be sent.
    ///
    /// **Scopes**: `subscriptions:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: open-world
    pub fn create(
        &self,
        payload: crate::v2026_10::subscriptions::unions::SubscriptionsCreateRequestUnion,
    ) -> crate::v2026_10::subscriptions::SubscriptionsCreate<'a, ClientService> {
        crate::v2026_10::subscriptions::SubscriptionsCreate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// Get a subscription by ID.
    ///
    /// **Scopes**: `subscriptions:read` `subscriptions:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_10::common::ids::SubscriptionId,
    ) -> crate::v2026_10::subscriptions::SubscriptionsGet<'a, ClientService> {
        crate::v2026_10::subscriptions::SubscriptionsGet {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// List subscriptions.
    ///
    /// **Scopes**: `subscriptions:read` `subscriptions:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_10::subscriptions::SubscriptionsList<'a, ClientService> {
        crate::v2026_10::subscriptions::SubscriptionsList {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Revoke a subscription, i.e cancel immediately.
    ///
    /// **Scopes**: `subscriptions:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn revoke(
        &self,
        id: crate::v2026_10::common::ids::SubscriptionId,
    ) -> crate::v2026_10::subscriptions::SubscriptionsRevoke<'a, ClientService> {
        crate::v2026_10::subscriptions::SubscriptionsRevoke {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// Update a subscription.
    ///
    /// **Scopes**: `subscriptions:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn update(
        &self,
        id: crate::v2026_10::common::ids::SubscriptionId,
        payload: crate::v2026_10::subscriptions::unions::SubscriptionUpdate,
    ) -> crate::v2026_10::subscriptions::SubscriptionsUpdate<'a, ClientService> {
        crate::v2026_10::subscriptions::SubscriptionsUpdate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
