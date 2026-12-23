//! Operations and data types for the `checkout_links` resource.
//!
//! The entry point is [`CheckoutLinks`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.checkout_links().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a checkout link.
//! - [`delete`](delete) — Delete a checkout link.
//! - [`get`](get) — Get a checkout link by ID.
//! - [`list`](list) — List checkout links.
//! - [`update`](update) — Update a checkout link.
pub mod create;
pub mod delete;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{create::*, delete::*, get::*, list::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CheckoutLinks<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CheckoutLinks<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a checkout link.
    ///
    /// **Scopes**: `checkout_links:write`
    ///
    /// > **Warning**: Looking to create a single use checkout session? Checkout
    /// > Links are probably **not** what you're looking for.
    /// >
    /// > Checkout Links are shareable links that generate checkout sessions
    /// > when opened. They are very handy to start a purchase from your website
    /// > or social media.
    /// >
    /// > However, if you want to start a checkout for one of your user **inside** your product, you should use the [Checkout Sessions API](https://docs.polar.sh/api-reference/checkouts/create-checkout-session).
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2027_01::checkout_links::types::CheckoutLinkCreateProducts,
    ) -> crate::v2027_01::checkout_links::CheckoutLinksCreate<'a, ClientService> {
        crate::v2027_01::checkout_links::CheckoutLinksCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete a checkout link.
    ///
    /// **Scopes**: `checkout_links:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn delete(
        &self,
        id: crate::v2027_01::common::ids::CheckoutLinkId,
    ) -> crate::v2027_01::checkout_links::CheckoutLinksDelete<'a, ClientService> {
        crate::v2027_01::checkout_links::CheckoutLinksDelete {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a checkout link by ID.
    ///
    /// **Scopes**: `checkout_links:read` `checkout_links:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2027_01::common::ids::CheckoutLinkId,
    ) -> crate::v2027_01::checkout_links::CheckoutLinksGet<'a, ClientService> {
        crate::v2027_01::checkout_links::CheckoutLinksGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// List checkout links.
    ///
    /// **Scopes**: `checkout_links:read` `checkout_links:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::checkout_links::CheckoutLinksList<'a, ClientService> {
        crate::v2027_01::checkout_links::CheckoutLinksList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update a checkout link.
    ///
    /// **Scopes**: `checkout_links:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2027_01::common::ids::CheckoutLinkId,
        payload: crate::v2027_01::checkout_links::types::CheckoutLinkUpdate,
    ) -> crate::v2027_01::checkout_links::CheckoutLinksUpdate<'a, ClientService> {
        crate::v2027_01::checkout_links::CheckoutLinksUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
