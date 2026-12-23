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
    add_embed_hosts::*, create::*, enums::*, get::*, get_external::*, list::*, list_embed_hosts::*,
    newtypes::*, remove_embed_host::*, types::*, unions::*, update::*, update_external::*,
};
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
        id: crate::v2027_01::models::common::ids::OrganizationId,
        payload: crate::v2027_01::models::organizations::types::OrganizationEmbedHostsAdd,
    ) -> crate::v2027_01::models::organizations::OrganizationsAddEmbedHosts<'a, ClientService> {
        crate::v2027_01::models::organizations::OrganizationsAddEmbedHosts {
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
        payload: crate::v2027_01::models::organizations::types::OrganizationCreate,
    ) -> crate::v2027_01::models::organizations::OrganizationsCreate<'a, ClientService> {
        crate::v2027_01::models::organizations::OrganizationsCreate {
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
        id: crate::v2027_01::models::common::ids::OrganizationId,
    ) -> crate::v2027_01::models::organizations::OrganizationsGet<'a, ClientService> {
        crate::v2027_01::models::organizations::OrganizationsGet {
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
    ) -> crate::v2027_01::models::organizations::OrganizationsGetExternal<'a, ClientService> {
        crate::v2027_01::models::organizations::OrganizationsGetExternal {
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
    pub fn list(
        &self,
    ) -> crate::v2027_01::models::organizations::OrganizationsList<'a, ClientService> {
        crate::v2027_01::models::organizations::OrganizationsList {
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
        id: crate::v2027_01::models::common::ids::OrganizationId,
    ) -> crate::v2027_01::models::organizations::OrganizationsListEmbedHosts<'a, ClientService>
    {
        crate::v2027_01::models::organizations::OrganizationsListEmbedHosts {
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
        id: crate::v2027_01::models::common::ids::OrganizationId,
        params: crate::v2027_01::models::organizations::OrganizationsRemoveEmbedHostParams,
    ) -> crate::v2027_01::models::organizations::OrganizationsRemoveEmbedHost<'a, ClientService>
    {
        crate::v2027_01::models::organizations::OrganizationsRemoveEmbedHost {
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
        id: crate::v2027_01::models::common::ids::OrganizationId,
        payload: crate::v2027_01::models::organizations::types::OrganizationUpdate,
    ) -> crate::v2027_01::models::organizations::OrganizationsUpdate<'a, ClientService> {
        crate::v2027_01::models::organizations::OrganizationsUpdate {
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
        payload: crate::v2027_01::models::organizations::types::OrganizationUpdate,
    ) -> crate::v2027_01::models::organizations::OrganizationsUpdateExternal<'a, ClientService>
    {
        crate::v2027_01::models::organizations::OrganizationsUpdateExternal {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            external_id,
            payload,
        }
    }
}
