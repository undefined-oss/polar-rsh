pub mod create;
pub mod newtypes;
pub mod types;
pub mod unions;
pub use self::{create::*, newtypes::*, types::*, unions::*};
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
        payload: crate::v2027_01::models::customer_sessions::unions::CustomerSessionsCreateRequestUnion,
    ) -> crate::v2027_01::models::customer_sessions::CustomerSessionsCreate<'a, ClientService> {
        crate::v2027_01::models::customer_sessions::CustomerSessionsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }
}
