//! Operations and data types for the `disputes` resource.
//!
//! The entry point is [`Disputes`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.disputes().accept()`.
//!
//! # Operations
//!
//! - [`accept`](accept) — Accept a dispute, conceding the chargeback.
//! - [`get`](get) — Get a dispute by ID.
//! - [`list`](list) — List disputes.
pub mod accept;
pub mod enums;
pub mod get;
pub mod list;
pub mod types;
pub use self::{accept::*, get::*, list::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Disputes<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Disputes<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Accept a dispute, conceding the chargeback.
    ///
    /// Closes the dispute with the processor (settling it as `lost`) and
    /// records the merchant's decision on the dispute's support case.
    ///
    /// **Scopes**: `disputes:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn accept(
        &self,
        id: crate::v2027_01::common::ids::DisputeId,
    ) -> crate::v2027_01::disputes::DisputesAccept<'a, ClientService> {
        crate::v2027_01::disputes::DisputesAccept {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a dispute by ID.
    ///
    /// **Scopes**: `disputes:read` `disputes:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2027_01::common::ids::DisputeId,
    ) -> crate::v2027_01::disputes::DisputesGet<'a, ClientService> {
        crate::v2027_01::disputes::DisputesGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// List disputes.
    ///
    /// **Scopes**: `disputes:read` `disputes:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::disputes::DisputesList<'a, ClientService> {
        crate::v2027_01::disputes::DisputesList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }
}
