//! Operations and data types for the `clients` resource.
//!
//! The entry point is [`Oauth2Clients`], reached through the accessors on
//! [`PolarClient`](super::super::client::PolarClient), for example
//! `client.oauth2().clients().oauth2()`.
pub mod oauth2;
pub use self::oauth2::Oauth2ClientsOauth2;
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Oauth2Clients<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Oauth2Clients<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Access the child [`Oauth2ClientsOauth2`](oauth2::Oauth2ClientsOauth2)
    /// resource.
    pub fn oauth2(
        &self,
    ) -> crate::v2026_04::oauth2::clients::oauth2::Oauth2ClientsOauth2<'a, ClientService> {
        crate::v2026_04::oauth2::clients::oauth2::Oauth2ClientsOauth2::new(self.client)
    }
}
