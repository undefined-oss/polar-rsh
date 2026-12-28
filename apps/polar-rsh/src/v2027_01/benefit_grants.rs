//! Operations and data types for the `benefit_grants` resource.
//!
//! The entry point is [`BenefitGrants`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.benefit_grants().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Manually grant a benefit to a customer or one of
//!   their members.
//! - [`list`](list) — List benefit grants across all benefits accessible to the
//!   authenticated subject.
//! - [`revoke`](revoke) — Manually revoke a benefit grant, including grants
//!   from purchases.
//! - [`update`](update) — Undo a manual revocation by setting
//!   `manually_revoked_at` to `None`.
pub mod create;
pub mod enums;
pub mod list;
pub mod newtypes;
pub mod revoke;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{create::*, list::*, revoke::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct BenefitGrants<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> BenefitGrants<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Manually grant a benefit to a customer or one of their members.
    ///
    /// Use either Polar IDs for every reference or external IDs for every
    /// reference. Fulfillment is asynchronous: the returned grant may not yet
    /// be granted. Meter-credit benefits cannot be granted manually.
    ///
    /// **Scopes**: `benefits:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: open-world
    pub fn create(
        &self,
        payload: crate::v2027_01::benefit_grants::unions::BenefitGrantsCreateRequestUnion,
    ) -> crate::v2027_01::benefit_grants::BenefitGrantsCreate<'a, ClientService> {
        crate::v2027_01::benefit_grants::BenefitGrantsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// List benefit grants across all benefits accessible to the authenticated
    /// subject.
    ///
    /// **Scopes**: `benefits:read` `benefits:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::benefit_grants::BenefitGrantsList<'a, ClientService> {
        crate::v2027_01::benefit_grants::BenefitGrantsList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Manually revoke a benefit grant, including grants from purchases.
    ///
    /// Revocation is asynchronous. Once manually revoked, this grant cannot be
    /// reactivated by renewal or fulfillment retries. Other grants may still
    /// provide access to the benefit. To undo a manual revocation, update the
    /// grant. Repeating this request is safe.
    ///
    /// **Scopes**: `benefits:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent, open-world
    pub fn revoke(
        &self,
        id: crate::v2027_01::common::ids::BenefitGrantId,
    ) -> crate::v2027_01::benefit_grants::BenefitGrantsRevoke<'a, ClientService> {
        crate::v2027_01::benefit_grants::BenefitGrantsRevoke {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Undo a manual revocation by setting `manually_revoked_at` to `None`.
    ///
    /// The grant keeps its original recipient and purchase, if any.
    /// Fulfillment is asynchronous. Repeating this request is safe.
    /// A purchase-scoped benefit is re-granted if the purchase still provides
    /// access.
    ///
    /// **Scopes**: `benefits:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: open-world
    pub fn update(
        &self,
        id: crate::v2027_01::common::ids::BenefitGrantId,
        payload: crate::v2027_01::benefit_grants::types::BenefitGrantUpdate,
    ) -> crate::v2027_01::benefit_grants::BenefitGrantsUpdate<'a, ClientService> {
        crate::v2027_01::benefit_grants::BenefitGrantsUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
