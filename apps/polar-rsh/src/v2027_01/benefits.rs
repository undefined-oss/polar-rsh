//! Operations and data types for the `benefits` resource.
//!
//! The entry point is [`Benefits`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.benefits().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a benefit, for example license keys, file
//!   downloads or Discord access.
//! - [`delete`](delete) — Delete a benefit.
//! - [`files`](files) — List the downloadable files for a benefit with their
//!   download statistics.
//! - [`get`](get) — Get a benefit by ID.
//! - [`get_external`](get_external) — Get a benefit by external ID.
//! - [`grants`](grants) — List the individual grants for a benefit.
//! - [`list`](list) — List benefits.
//! - [`update`](update) — Update a benefit.
pub mod create;
pub mod delete;
pub mod enums;
pub mod files;
pub mod get;
pub mod get_external;
pub mod grants;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{
    create::*, delete::*, files::*, get::*, get_external::*, grants::*, list::*, update::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Benefits<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Benefits<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a benefit, for example license keys, file downloads or Discord
    /// access.
    ///
    /// **Scopes**: `benefits:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2027_01::benefits::unions::BenefitCreate,
    ) -> crate::v2027_01::benefits::BenefitsCreate<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete a benefit.
    ///
    /// > [!WARNING]
    /// > Every grants associated with the benefit will be revoked.
    /// > Users will lose access to the benefit.
    ///
    /// **Scopes**: `benefits:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn delete(
        &self,
        id: crate::v2027_01::common::ids::BenefitId,
    ) -> crate::v2027_01::benefits::BenefitsDelete<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsDelete {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// List the downloadable files for a benefit with their download
    /// statistics.
    ///
    /// **Scopes**: `benefits:read` `benefits:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn files(
        &self,
        id: crate::v2027_01::common::ids::BenefitId,
    ) -> crate::v2027_01::benefits::BenefitsFiles<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsFiles {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
            id,
        }
    }

    /// Get a benefit by ID.
    ///
    /// **Scopes**: `benefits:read` `benefits:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2027_01::common::ids::BenefitId,
    ) -> crate::v2027_01::benefits::BenefitsGet<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a benefit by external ID.
    ///
    /// **Scopes**: `benefits:read` `benefits:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get_external(
        &self,
        external_id: String,
    ) -> crate::v2027_01::benefits::BenefitsGetExternal<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsGetExternal {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            external_id,
        }
    }

    /// List the individual grants for a benefit.
    ///
    /// It's especially useful to check if a user has been granted a benefit.
    ///
    /// **Scopes**: `benefits:read` `benefits:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn grants(
        &self,
        id: crate::v2027_01::common::ids::BenefitId,
    ) -> crate::v2027_01::benefits::BenefitsGrants<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsGrants {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
            id,
        }
    }

    /// List benefits.
    ///
    /// **Scopes**: `benefits:read` `benefits:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::benefits::BenefitsList<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update a benefit.
    ///
    /// **Scopes**: `benefits:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn update(
        &self,
        id: crate::v2027_01::common::ids::BenefitId,
        payload: crate::v2027_01::benefits::unions::BenefitsUpdateRequestUnion,
    ) -> crate::v2027_01::benefits::BenefitsUpdate<'a, ClientService> {
        crate::v2027_01::benefits::BenefitsUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
