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
//! - [`list`](list) — List meters.
//! - [`quantities`](quantities) — Get quantities of a meter over a time period.
//! - [`update`](update) — Update a meter.
pub mod create;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod quantities;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{create::*, get::*, list::*, quantities::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Meters<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Meters<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a meter.
    ///
    /// **Scopes**: `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2026_04::meters::types::MeterCreate,
    ) -> crate::v2026_04::meters::MetersCreate<'a, ClientService> {
        crate::v2026_04::meters::MetersCreate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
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
        id: crate::v2026_04::common::ids::MeterId,
    ) -> crate::v2026_04::meters::MetersGet<'a, ClientService> {
        crate::v2026_04::meters::MetersGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List meters.
    ///
    /// **Scopes**: `meters:read` `meters:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::meters::MetersList<'a, ClientService> {
        crate::v2026_04::meters::MetersList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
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
        id: crate::v2026_04::common::ids::MeterId,
        params: crate::v2026_04::meters::MetersQuantitiesParams,
    ) -> crate::v2026_04::meters::MetersQuantities<'a, ClientService> {
        crate::v2026_04::meters::MetersQuantities {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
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
        id: crate::v2026_04::common::ids::MeterId,
        payload: crate::v2026_04::meters::types::MeterUpdate,
    ) -> crate::v2026_04::meters::MetersUpdate<'a, ClientService> {
        crate::v2026_04::meters::MetersUpdate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
