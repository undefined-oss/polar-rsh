//! Operations and data types for the `checkouts` resource.
//!
//! The entry point is [`Checkouts`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.checkouts().client_confirm()`.
//!
//! # Operations
//!
//! - [`client_confirm`](client_confirm) — Confirm a checkout session by client
//!   secret.
//! - [`client_get`](client_get) — Get a checkout session by client secret.
//! - [`client_update`](client_update) — Update a checkout session by client
//!   secret.
//! - [`create`](create) — Create a checkout session.
//! - [`get`](get) — Get a checkout session by ID.
//! - [`list`](list) — List checkout sessions.
//! - [`update`](update) — Update a checkout session.
pub mod aliases;
pub mod client_confirm;
pub mod client_get;
pub mod client_update;
pub mod create;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{
    client_confirm::*, client_get::*, client_update::*, create::*, get::*, list::*, update::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Checkouts<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Checkouts<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Confirm a checkout session by client secret.
    ///
    /// Orders and subscriptions will be processed.
    ///
    /// **Token subjects**: `Anonymous` `User`
    pub fn client_confirm(
        &self,
        client_secret: String,
        payload: crate::v2026_10::checkouts::types::CheckoutConfirmStripe,
    ) -> crate::v2026_10::checkouts::CheckoutsClientConfirm<'a, ClientService> {
        crate::v2026_10::checkouts::CheckoutsClientConfirm {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            client_secret,
            payload,
        }
    }

    /// Get a checkout session by client secret.
    pub fn client_get(
        &self,
        client_secret: String,
    ) -> crate::v2026_10::checkouts::CheckoutsClientGet<'a, ClientService> {
        crate::v2026_10::checkouts::CheckoutsClientGet {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            client_secret,
        }
    }

    /// Update a checkout session by client secret.
    pub fn client_update(
        &self,
        client_secret: String,
        payload: crate::v2026_10::checkouts::types::CheckoutUpdatePublic,
    ) -> crate::v2026_10::checkouts::CheckoutsClientUpdate<'a, ClientService> {
        crate::v2026_10::checkouts::CheckoutsClientUpdate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            client_secret,
            payload,
        }
    }

    /// Create a checkout session.
    ///
    /// **Scopes**: `checkouts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2026_10::checkouts::aliases::CheckoutCreate,
    ) -> crate::v2026_10::checkouts::CheckoutsCreate<'a, ClientService> {
        crate::v2026_10::checkouts::CheckoutsCreate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// Get a checkout session by ID.
    ///
    /// **Scopes**: `checkouts:read` `checkouts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_10::common::ids::CheckoutId,
    ) -> crate::v2026_10::checkouts::CheckoutsGet<'a, ClientService> {
        crate::v2026_10::checkouts::CheckoutsGet {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// List checkout sessions.
    ///
    /// **Scopes**: `checkouts:read` `checkouts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_10::checkouts::CheckoutsList<'a, ClientService> {
        crate::v2026_10::checkouts::CheckoutsList {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update a checkout session.
    ///
    /// **Scopes**: `checkouts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2026_10::common::ids::CheckoutId,
        payload: crate::v2026_10::checkouts::types::CheckoutUpdate,
    ) -> crate::v2026_10::checkouts::CheckoutsUpdate<'a, ClientService> {
        crate::v2026_10::checkouts::CheckoutsUpdate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
