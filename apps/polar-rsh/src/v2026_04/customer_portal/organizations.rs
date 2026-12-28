//! Operations and data types for the `organizations` resource.
//!
//! The entry point is [`CustomerPortalOrganizations`], reached through the
//! accessors on [`PolarClient`](super::super::client::PolarClient), for example
//! `client.customer_portal().organizations().get()`.
//!
//! # Operations
//!
//! - [`get`](get) — Get a customer portal's organization by slug.
pub mod get;
pub use self::get::*;
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerPortalOrganizations<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerPortalOrganizations<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Get a customer portal's organization by slug.
    pub fn get(
        &self,
        slug: String,
    ) -> crate::v2026_04::customer_portal::organizations::CustomerPortalOrganizationsGet<
        'a,
        ClientService,
    > {
        crate::v2026_04::customer_portal::organizations::CustomerPortalOrganizationsGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            slug,
        }
    }
}
