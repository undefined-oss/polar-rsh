pub mod create;
pub mod newtypes;
pub mod types;
pub mod unions;
pub use self::{create::*, newtypes::*, types::*, unions::*};
pub struct CustomerSessions<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerSessions<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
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
        payload: crate::v2026_04::models::customer_sessions::unions::CustomerSessionsCreateRequestUnion,
    ) -> crate::v2026_04::models::customer_sessions::CustomerSessionsCreate<'a, ClientService> {
        crate::v2026_04::models::customer_sessions::CustomerSessionsCreate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }
}
