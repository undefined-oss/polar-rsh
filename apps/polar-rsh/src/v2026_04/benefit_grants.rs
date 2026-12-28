//! Operations and data types for the `benefit_grants` resource.
//!
//! The entry point is [`BenefitGrants`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.benefit_grants().list()`.
//!
//! # Operations
//!
//! - [`list`](list) — List benefit grants across all benefits accessible to the
//!   authenticated subject.
pub mod enums;
pub mod list;
pub mod types;
pub mod unions;
pub use self::list::*;
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct BenefitGrants<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> BenefitGrants<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// List benefit grants across all benefits accessible to the authenticated
    /// subject.
    ///
    /// **Scopes**: `benefits:read` `benefits:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::benefit_grants::BenefitGrantsList<'a, ClientService> {
        crate::v2026_04::benefit_grants::BenefitGrantsList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }
}
