pub mod enums;
pub mod get;
pub mod list;
pub mod types;
pub use self::{enums::*, get::*, list::*, types::*};
pub struct CustomerMeters<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerMeters<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Get a customer meter by ID.
    ///
    /// **Scopes**: `customer_meters:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_04::models::common::ids::CustomerMeterId,
    ) -> crate::v2026_04::models::customer_meters::CustomerMetersGet<'a, ClientService> {
        crate::v2026_04::models::customer_meters::CustomerMetersGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List customer meters.
    ///
    /// **Scopes**: `customer_meters:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(
        &self,
    ) -> crate::v2026_04::models::customer_meters::CustomerMetersList<'a, ClientService> {
        crate::v2026_04::models::customer_meters::CustomerMetersList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }
}
