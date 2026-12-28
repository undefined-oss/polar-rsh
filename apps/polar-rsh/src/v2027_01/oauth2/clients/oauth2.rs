//! Operations and data types for the `oauth2` resource.
//!
//! The entry point is [`Oauth2ClientsOauth2`], reached through the accessors on
//! [`PolarClient`](super::super::super::client::PolarClient), for example
//! `client.oauth2().clients().oauth2().create_client()`.
//!
//! # Operations
//!
//! - [`create_client`](create_client) — Create an OAuth2 client.
//! - [`delete_client`](delete_client) — Delete an OAuth2 client.
//! - [`get_client`](get_client) — Get an OAuth2 client by Client ID.
//! - [`update_client`](update_client) — Update an OAuth2 client.
pub mod create_client;
pub mod delete_client;
pub mod get_client;
pub mod update_client;
pub use self::{create_client::*, delete_client::*, get_client::*, update_client::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Oauth2ClientsOauth2<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Oauth2ClientsOauth2<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create an OAuth2 client.
    ///
    /// **Token subjects**: `Anonymous` `User`
    pub fn create_client(
        &self,
        payload: crate::v2027_01::oauth2::types::OAuth2ClientConfiguration,
    ) -> crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2CreateClient<'a, ClientService>
    {
        crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2CreateClient {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete an OAuth2 client.
    ///
    /// **Token subjects**: `Anonymous` `User`
    pub fn delete_client(
        &self,
        client_id: String,
    ) -> crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2DeleteClient<'a, ClientService>
    {
        crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2DeleteClient {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            client_id,
        }
    }

    /// Get an OAuth2 client by Client ID.
    ///
    /// **Token subjects**: `Anonymous` `User`
    pub fn get_client(
        &self,
        client_id: String,
    ) -> crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2GetClient<'a, ClientService>
    {
        crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2GetClient {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            client_id,
        }
    }

    /// Update an OAuth2 client.
    ///
    /// **Token subjects**: `Anonymous` `User`
    pub fn update_client(
        &self,
        client_id: String,
        payload: crate::v2027_01::oauth2::types::OAuth2ClientConfigurationUpdate,
    ) -> crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2UpdateClient<'a, ClientService>
    {
        crate::v2027_01::oauth2::clients::oauth2::Oauth2ClientsOauth2UpdateClient {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            client_id,
            payload,
        }
    }
}
