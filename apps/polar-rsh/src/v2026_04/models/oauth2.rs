pub mod authorize;
pub mod clients;
pub mod enums;
pub mod introspect_token;
pub mod newtypes;
pub mod request_token;
pub mod revoke_token;
pub mod types;
pub mod unions;
pub mod userinfo;
pub use self::{
    authorize::*, clients::Oauth2Clients, enums::*, introspect_token::*, newtypes::*,
    request_token::*, revoke_token::*, types::*, unions::*, userinfo::*,
};
pub struct Oauth2<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Oauth2<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Authorize
    ///
    /// **Token subjects**: `Anonymous` `User`
    pub fn authorize(&self) -> crate::v2026_04::models::oauth2::Oauth2Authorize<'a, ClientService> {
        crate::v2026_04::models::oauth2::Oauth2Authorize {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
        }
    }

    /// Get information about an access token.
    pub fn introspect_token(
        &self,
        payload: crate::v2026_04::models::oauth2::types::IntrospectTokenRequest,
    ) -> crate::v2026_04::models::oauth2::Oauth2IntrospectToken<'a, ClientService> {
        crate::v2026_04::models::oauth2::Oauth2IntrospectToken {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }

    /// Request an access token using a valid grant.
    pub fn request_token(
        &self,
        payload: crate::v2026_04::models::oauth2::unions::Oauth2RequestTokenRequestUnion,
    ) -> crate::v2026_04::models::oauth2::Oauth2RequestToken<'a, ClientService> {
        crate::v2026_04::models::oauth2::Oauth2RequestToken {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }

    /// Revoke an access token or a refresh token.
    pub fn revoke_token(
        &self,
        payload: crate::v2026_04::models::oauth2::types::RevokeTokenRequest,
    ) -> crate::v2026_04::models::oauth2::Oauth2RevokeToken<'a, ClientService> {
        crate::v2026_04::models::oauth2::Oauth2RevokeToken {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }

    /// Get information about the authenticated user.
    pub fn userinfo(&self) -> crate::v2026_04::models::oauth2::Oauth2Userinfo<'a, ClientService> {
        crate::v2026_04::models::oauth2::Oauth2Userinfo {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
        }
    }

    pub fn clients(
        &self,
    ) -> crate::v2026_04::models::oauth2::clients::Oauth2Clients<'a, ClientService> {
        crate::v2026_04::models::oauth2::clients::Oauth2Clients::new(self.client)
    }
}
