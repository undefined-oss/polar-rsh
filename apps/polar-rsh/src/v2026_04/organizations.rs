//! Operations and data types for the `organizations` resource.
//!
//! The entry point is [`Organizations`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.organizations().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create an organization.
//! - [`get`](get) — Get an organization by ID.
//! - [`list`](list) — List organizations.
//! - [`update`](update) — Update an organization.
pub mod create;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{create::*, get::*, list::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Organizations<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Organizations<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create an organization.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Agent` `User`
    pub fn create(
        &self,
        payload: crate::v2026_04::organizations::types::OrganizationCreate,
    ) -> crate::v2026_04::organizations::OrganizationsCreate<'a, ClientService> {
        crate::v2026_04::organizations::OrganizationsCreate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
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
        id: crate::v2026_04::common::ids::OrganizationId,
    ) -> crate::v2026_04::organizations::OrganizationsGet<'a, ClientService> {
        crate::v2026_04::organizations::OrganizationsGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List organizations.
    ///
    /// **Scopes**: `organizations:read` `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::organizations::OrganizationsList<'a, ClientService> {
        crate::v2026_04::organizations::OrganizationsList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update an organization.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2026_04::common::ids::OrganizationId,
        payload: crate::v2026_04::organizations::types::OrganizationUpdate,
    ) -> crate::v2026_04::organizations::OrganizationsUpdate<'a, ClientService> {
        crate::v2026_04::organizations::OrganizationsUpdate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
