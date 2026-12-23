pub mod create;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod revoke;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{
    create::*, enums::*, get::*, list::*, newtypes::*, revoke::*, types::*, unions::*, update::*,
};
pub struct Subscriptions<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Subscriptions<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a subscription programmatically.
    ///
    /// Supports free products and paid products with a trial that does not
    /// require upfront payment setup. Paid subscriptions start with the
    /// product's configured trial period. For other paid products, use the
    /// checkout flow.
    ///
    /// Reference the customer by Polar ID or external ID. Reference the product
    /// by Polar ID, or by external ID together with an external customer ID.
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
        payload: crate::v2027_01::models::subscriptions::unions::SubscriptionsCreateRequestUnion,
    ) -> crate::v2027_01::models::subscriptions::SubscriptionsCreate<'a, ClientService> {
        crate::v2027_01::models::subscriptions::SubscriptionsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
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
        id: crate::v2027_01::models::common::ids::SubscriptionId,
    ) -> crate::v2027_01::models::subscriptions::SubscriptionsGet<'a, ClientService> {
        crate::v2027_01::models::subscriptions::SubscriptionsGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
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
    pub fn list(
        &self,
    ) -> crate::v2027_01::models::subscriptions::SubscriptionsList<'a, ClientService> {
        crate::v2027_01::models::subscriptions::SubscriptionsList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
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
        id: crate::v2027_01::models::common::ids::SubscriptionId,
    ) -> crate::v2027_01::models::subscriptions::SubscriptionsRevoke<'a, ClientService> {
        crate::v2027_01::models::subscriptions::SubscriptionsRevoke {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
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
        id: crate::v2027_01::models::common::ids::SubscriptionId,
        payload: crate::v2027_01::models::subscriptions::unions::SubscriptionUpdate,
    ) -> crate::v2027_01::models::subscriptions::SubscriptionsUpdate<'a, ClientService> {
        crate::v2027_01::models::subscriptions::SubscriptionsUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
