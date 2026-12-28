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
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerSessions<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a customer session.
    ///
    /// Pass `member_id` or `external_member_id` to create a member session for
    /// a specific member of a team customer. If you omit both, Polar creates a
    /// member session for the customer's owner.
    ///
    /// **Scopes**: `customer_sessions:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2027_01::customer_sessions::unions::CustomerSessionsCreateRequestUnion,
    ) -> crate::v2027_01::customer_sessions::CustomerSessionsCreate<'a, ClientService> {
        crate::v2027_01::customer_sessions::CustomerSessionsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }
}
