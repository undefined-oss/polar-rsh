//! Operations and data types for the `downloadables` resource.
//!
//! The entry point is [`CustomerPortalDownloadables`], reached through the
//! accessors on [`PolarClient`](super::super::client::PolarClient), for example
//! `client.customer_portal().downloadables().list()`.
//!
//! # Operations
//!
//! - [`list`](list) — **Scopes**: `customer_portal:read`
//!   `customer_portal:write`
pub mod list;
pub use self::list::*;
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerPortalDownloadables<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerPortalDownloadables<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// **Token subjects**: `Customer` `Member`
    pub fn list(
        &self,
    ) -> crate::v2026_04::customer_portal::downloadables::CustomerPortalDownloadablesList<
        'a,
        ClientService,
    > {
        crate::v2026_04::customer_portal::downloadables::CustomerPortalDownloadablesList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }
}
