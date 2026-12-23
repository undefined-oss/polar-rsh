pub mod oauth2;
pub use self::oauth2::Oauth2ClientsOauth2;
pub struct Oauth2Clients<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Oauth2Clients<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    pub fn oauth2(
        &self,
    ) -> crate::v2026_10::models::oauth2::clients::oauth2::Oauth2ClientsOauth2<'a, ClientService>
    {
        crate::v2026_10::models::oauth2::clients::oauth2::Oauth2ClientsOauth2::new(self.client)
    }
}
