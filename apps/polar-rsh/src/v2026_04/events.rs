//! Operations and data types for the `events` resource.
//!
//! The entry point is [`Events`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.events().get()`.
//!
//! # Operations
//!
//! - [`get`](get) — Get an event by ID.
//! - [`ingest`](ingest) — Ingest batch of events.
//! - [`list`](list) — List events.
//! - [`list_names`](list_names) — List event names.
pub mod enums;
pub mod get;
pub mod ingest;
pub mod list;
pub mod list_names;
pub mod newtypes;
pub mod types;
pub mod unions;
pub use self::{get::*, ingest::*, list::*, list_names::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Events<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Events<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Get an event by ID.
    ///
    /// **Scopes**: `events:read` `events:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_04::common::ids::EventId,
    ) -> crate::v2026_04::events::EventsGet<'a, ClientService> {
        crate::v2026_04::events::EventsGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// Ingest batch of events.
    ///
    /// **Scopes**: `events:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn ingest(
        &self,
        payload: crate::v2026_04::events::types::EventsIngest,
    ) -> crate::v2026_04::events::EventsIngestOperation<'a, ClientService> {
        crate::v2026_04::events::EventsIngestOperation {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }

    /// List events.
    ///
    /// **Scopes**: `events:read` `events:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn list(&self) -> crate::v2026_04::events::EventsList<'a, ClientService> {
        crate::v2026_04::events::EventsList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }

    /// List event names.
    ///
    /// **Scopes**: `events:read` `events:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list_names(&self) -> crate::v2026_04::events::EventsListNames<'a, ClientService> {
        crate::v2026_04::events::EventsListNames {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }
}
