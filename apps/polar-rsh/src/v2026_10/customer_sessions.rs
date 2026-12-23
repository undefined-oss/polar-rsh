//! Operations and data types for the `customer_sessions` resource.
//!
//! The entry point is [`CustomerSessions`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.customer_sessions().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a customer session.
pub mod create;
pub mod newtypes;
pub mod types;
pub mod unions;
pub use self::create::*;
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerSessions<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerSessions<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a customer session.
    ///
    /// This automatically creates a member session for the owner member
    /// of the customer.
    ///
    /// **Scopes**: `customer_sessions:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2026_10::customer_sessions::unions::CustomerSessionsCreateRequestUnion,
    ) -> crate::v2026_10::customer_sessions::CustomerSessionsCreate<'a, ClientService> {
        crate::v2026_10::customer_sessions::CustomerSessionsCreate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }
}
