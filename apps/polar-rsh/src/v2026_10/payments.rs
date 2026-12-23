//! Operations and data types for the `payments` resource.
//!
//! The entry point is [`Payments`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.payments().get()`.
//!
//! # Operations
//!
//! - [`get`](get) — Get a payment by ID.
//! - [`list`](list) — List payments.
pub mod enums;
pub mod get;
pub mod list;
pub mod types;
pub mod unions;
pub use self::{get::*, list::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Payments<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Payments<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Get a payment by ID.
    ///
    /// **Scopes**: `payments:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_10::common::ids::PaymentId,
    ) -> crate::v2026_10::payments::PaymentsGet<'a, ClientService> {
        crate::v2026_10::payments::PaymentsGet {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// List payments.
    ///
    /// **Scopes**: `payments:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_10::payments::PaymentsList<'a, ClientService> {
        crate::v2026_10::payments::PaymentsList {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }
}
