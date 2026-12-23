//! Operations and data types for the `event_types` resource.
//!
//! The entry point is [`EventTypes`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.event_types().list()`.
//!
//! # Operations
//!
//! - [`list`](list) — List event types with aggregated statistics.
//! - [`update`](update) — Update an event type's label.
pub mod enums;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod update;
pub use self::{list::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct EventTypes<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> EventTypes<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// List event types with aggregated statistics.
    ///
    /// **Scopes**: `events:read` `events:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::event_types::EventTypesList<'a, ClientService> {
        crate::v2026_04::event_types::EventTypesList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update an event type's label.
    ///
    /// **Scopes**: `events:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2026_04::common::ids::EventTypeId,
        payload: crate::v2026_04::event_types::types::EventTypeUpdate,
    ) -> crate::v2026_04::event_types::EventTypesUpdate<'a, ClientService> {
        crate::v2026_04::event_types::EventTypesUpdate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
