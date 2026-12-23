//! Operations and data types for the `organization_domains` resource.
//!
//! The entry point is [`OrganizationDomains`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.organization_domains().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Add a domain to an organization, pending
//!   verification.
//! - [`delete`](delete) — Remove a domain from an organization.
//! - [`list`](list) — List the domains of an organization, verified or pending.
//! - [`verify`](verify) — Verify a domain by looking up its DNS TXT record.
pub mod create;
pub mod delete;
pub mod list;
pub mod types;
pub mod verify;
pub use self::{create::*, delete::*, list::*, verify::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct OrganizationDomains<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> OrganizationDomains<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Add a domain to an organization, pending verification.
    ///
    /// Add a DNS TXT record with the returned `verification_record_name` and
    /// `verification_record_value`, then verify the domain.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn create(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
        payload: crate::v2027_01::organization_domains::types::OrganizationDomainCreate,
    ) -> crate::v2027_01::organization_domains::OrganizationDomainsCreate<'a, ClientService> {
        crate::v2027_01::organization_domains::OrganizationDomainsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }

    /// Remove a domain from an organization.
    ///
    /// Apple Pay and Google Pay stop on its hosts. The domain stays in the
    /// embed hosts.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent, open-world
    pub fn delete(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
        domain_id: crate::v2027_01::common::ids::DomainId,
    ) -> crate::v2027_01::organization_domains::OrganizationDomainsDelete<'a, ClientService> {
        crate::v2027_01::organization_domains::OrganizationDomainsDelete {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            domain_id,
        }
    }

    /// List the domains of an organization, verified or pending.
    ///
    /// **Scopes**: `organizations:read` `organizations:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
    ) -> crate::v2027_01::organization_domains::OrganizationDomainsList<'a, ClientService> {
        crate::v2027_01::organization_domains::OrganizationDomainsList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
            id,
        }
    }

    /// Verify a domain by looking up its DNS TXT record.
    ///
    /// Adds the domain and its subdomains to the embed hosts. Once the
    /// organization can take payments, Apple Pay and Google Pay work on them.
    /// DNS changes can take a few minutes to propagate: retry on a 400.
    /// Verifying a verified domain returns it unchanged.
    ///
    /// **Scopes**: `organizations:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: open-world
    pub fn verify(
        &self,
        id: crate::v2027_01::common::ids::OrganizationId,
        domain_id: crate::v2027_01::common::ids::DomainId,
    ) -> crate::v2027_01::organization_domains::OrganizationDomainsVerify<'a, ClientService> {
        crate::v2027_01::organization_domains::OrganizationDomainsVerify {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            domain_id,
        }
    }
}
