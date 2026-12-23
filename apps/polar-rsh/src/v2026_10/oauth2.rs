//! Operations and data types for the `oauth2` resource.
//!
//! The entry point is [`Oauth2`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.oauth2().authorize()`.
//!
//! # Operations
//!
//! - [`authorize`](authorize) — Authorize
//! - [`introspect_token`](introspect_token) — Get information about an access
//!   token.
//! - [`request_token`](request_token) — Request an access token using a valid
//!   grant.
//! - [`revoke_token`](revoke_token) — Revoke an access token or a refresh
//!   token.
//! - [`userinfo`](userinfo) — Get information about the authenticated user.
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
    authorize::*, clients::Oauth2Clients, introspect_token::*, request_token::*, revoke_token::*,
    userinfo::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Oauth2<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Oauth2<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Authorize
    ///
    /// **Token subjects**: `Anonymous` `User`
    pub fn authorize(&self) -> crate::v2026_10::oauth2::Oauth2Authorize<'a, ClientService> {
        crate::v2026_10::oauth2::Oauth2Authorize {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
        }
    }

    /// Get information about an access token.
    pub fn introspect_token(
        &self,
        payload: crate::v2026_10::oauth2::types::IntrospectTokenRequest,
    ) -> crate::v2026_10::oauth2::Oauth2IntrospectToken<'a, ClientService> {
        crate::v2026_10::oauth2::Oauth2IntrospectToken {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// Request an access token using a valid grant.
    pub fn request_token(
        &self,
        payload: crate::v2026_10::oauth2::unions::Oauth2RequestTokenRequestUnion,
    ) -> crate::v2026_10::oauth2::Oauth2RequestToken<'a, ClientService> {
        crate::v2026_10::oauth2::Oauth2RequestToken {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// Revoke an access token or a refresh token.
    pub fn revoke_token(
        &self,
        payload: crate::v2026_10::oauth2::types::RevokeTokenRequest,
    ) -> crate::v2026_10::oauth2::Oauth2RevokeToken<'a, ClientService> {
        crate::v2026_10::oauth2::Oauth2RevokeToken {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// Get information about the authenticated user.
    pub fn userinfo(&self) -> crate::v2026_10::oauth2::Oauth2Userinfo<'a, ClientService> {
        crate::v2026_10::oauth2::Oauth2Userinfo {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
        }
    }

    /// Access the child [`Oauth2Clients`](clients::Oauth2Clients) resource.
    pub fn clients(&self) -> crate::v2026_10::oauth2::clients::Oauth2Clients<'a, ClientService> {
        crate::v2026_10::oauth2::clients::Oauth2Clients::new(self.client)
    }
}
