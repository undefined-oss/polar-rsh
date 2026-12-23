//! Operations and data types for the `organizations` resource.
//!
//! The entry point is [`Organizations`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.organizations().add_embed_hosts()`.
//!
//! # Operations
//!
//! - [`add_embed_hosts`](add_embed_hosts) — Allow hosts to embed an
//!   organization's checkout.
//! - [`create`](create) — Create an organization.
//! - [`get`](get) — Get an organization by ID.
//! - [`get_external`](get_external) — Get an organization by external ID.
//! - [`list`](list) — List organizations.
//! - [`list_embed_hosts`](list_embed_hosts) — List the hosts allowed to embed
//!   an organization's checkout.
//! - [`remove_embed_host`](remove_embed_host) — Stop a host from embedding an
//!   organization's checkout.
//! - [`update`](update) — Update an organization.
//! - [`update_external`](update_external) — Update an organization by external
//!   ID.
pub mod add_embed_hosts;
pub mod create;
pub mod enums;
pub mod get;
pub mod get_external;
pub mod list;
pub mod list_embed_hosts;
pub mod newtypes;
pub mod remove_embed_host;
pub mod types;
pub mod unions;
pub mod update;
pub mod update_external;
pub use self::{
    add_embed_hosts::*, create::*, get::*, get_external::*, list::*, list_embed_hosts::*,
    remove_embed_host::*, update::*, update_external::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Organizations<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Organizations<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Allow hosts to embed an organization's checkout.
    ///
    /// Hosts already on the list are left as they are.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn add_embed_hosts(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
        payload: crate::v2027_01::organizations::types::OrganizationEmbedHostsAdd,
    ) -> crate::v2027_01::organizations::OrganizationsAddEmbedHosts<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsAddEmbedHosts {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }

    /// Create an organization.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2027_01::organizations::types::OrganizationCreate,
    ) -> crate::v2027_01::organizations::OrganizationsCreate<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Get an organization by ID.
    ///
    /// **Scopes**: `organizations:read` `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
    ) -> crate::v2027_01::organizations::OrganizationsGet<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get an organization by external ID.
    ///
    /// **Scopes**: `organizations:read` `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn get_external(
        &self,
        external_id: String,
    ) -> crate::v2027_01::organizations::OrganizationsGetExternal<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsGetExternal {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            external_id,
        }
    }

    /// List organizations.
    ///
    /// **Scopes**: `organizations:read` `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::organizations::OrganizationsList<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// List the hosts allowed to embed an organization's checkout.
    ///
    /// **Scopes**: `organizations:read` `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list_embed_hosts(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
    ) -> crate::v2027_01::organizations::OrganizationsListEmbedHosts<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsListEmbedHosts {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Stop a host from embedding an organization's checkout.
    ///
    /// Embeds on that host stop working at once.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn remove_embed_host(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
        params: crate::v2027_01::organizations::OrganizationsRemoveEmbedHostParams,
    ) -> crate::v2027_01::organizations::OrganizationsRemoveEmbedHost<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsRemoveEmbedHost {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            params,
        }
    }

    /// Update an organization.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
        payload: crate::v2027_01::organizations::types::OrganizationUpdate,
    ) -> crate::v2027_01::organizations::OrganizationsUpdate<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }

    /// Update an organization by external ID.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn update_external(
        &self,
        external_id: String,
        payload: crate::v2027_01::organizations::types::OrganizationUpdate,
    ) -> crate::v2027_01::organizations::OrganizationsUpdateExternal<'a, ClientService> {
        crate::v2027_01::organizations::OrganizationsUpdateExternal {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            external_id,
            payload,
        }
    }
}
