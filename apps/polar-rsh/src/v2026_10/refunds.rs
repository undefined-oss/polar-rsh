//! Operations and data types for the `refunds` resource.
//!
//! The entry point is [`Refunds`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.refunds().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a refund.
//! - [`list`](list) — List refunds.
pub mod create;
pub mod enums;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub use self::{create::*, list::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Refunds<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Refunds<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a refund.
    ///
    /// **Scopes**: `refunds:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn create(
        &self,
        payload: crate::v2026_10::refunds::types::RefundCreate,
    ) -> crate::v2026_10::refunds::RefundsCreate<'a, ClientService> {
        crate::v2026_10::refunds::RefundsCreate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// List refunds.
    ///
    /// **Scopes**: `refunds:read` `refunds:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_10::refunds::RefundsList<'a, ClientService> {
        crate::v2026_10::refunds::RefundsList {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }
}
