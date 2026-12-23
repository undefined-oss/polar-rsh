//! Operations and data types for the `meters` resource.
//!
//! The entry point is [`Meters`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.meters().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a meter.
//! - [`get`](get) — Get a meter by ID.
//! - [`get_external`](get_external) — Get a meter by external ID.
//! - [`list`](list) — List meters.
//! - [`quantities`](quantities) — Get quantities of a meter over a time period.
//! - [`update`](update) — Update a meter.
pub mod create;
pub mod enums;
pub mod get;
pub mod get_external;
pub mod list;
pub mod newtypes;
pub mod quantities;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{create::*, get::*, get_external::*, list::*, quantities::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Meters<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Meters<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a meter.
    ///
    /// **Scopes**: `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2027_01::meters::types::MeterCreate,
    ) -> crate::v2027_01::meters::MetersCreate<'a, ClientService> {
        crate::v2027_01::meters::MetersCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Get a meter by ID.
    ///
    /// **Scopes**: `meters:read` `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2027_01::common::ids::MeterId,
    ) -> crate::v2027_01::meters::MetersGet<'a, ClientService> {
        crate::v2027_01::meters::MetersGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a meter by external ID.
    ///
    /// **Scopes**: `meters:read` `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get_external(
        &self,
        external_id: String,
    ) -> crate::v2027_01::meters::MetersGetExternal<'a, ClientService> {
        crate::v2027_01::meters::MetersGetExternal {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            external_id,
        }
    }

    /// List meters.
    ///
    /// **Scopes**: `meters:read` `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::meters::MetersList<'a, ClientService> {
        crate::v2027_01::meters::MetersList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Get quantities of a meter over a time period.
    ///
    /// **Scopes**: `meters:read` `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn quantities(
        &self,
        id: crate::v2027_01::common::ids::MeterId,
        params: crate::v2027_01::meters::MetersQuantitiesParams,
    ) -> crate::v2027_01::meters::MetersQuantities<'a, ClientService> {
        crate::v2027_01::meters::MetersQuantities {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            params,
        }
    }

    /// Update a meter.
    ///
    /// **Scopes**: `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn update(
        &self,
        id: crate::v2027_01::common::ids::MeterId,
        payload: crate::v2027_01::meters::types::MeterUpdate,
    ) -> crate::v2027_01::meters::MetersUpdate<'a, ClientService> {
        crate::v2027_01::meters::MetersUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
