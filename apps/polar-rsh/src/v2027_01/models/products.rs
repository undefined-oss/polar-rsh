pub mod create;
pub mod delete;
pub mod enums;
pub mod get;
pub mod get_external;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub mod update_benefits;
pub use self::{
    create::*, delete::*, enums::*, get::*, get_external::*, list::*, newtypes::*, types::*,
    unions::*, update::*, update_benefits::*,
};
pub struct Products<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Products<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a product.
    ///
    /// **Scopes**: `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: open-world
    pub fn create(
        &self,
        payload: crate::v2027_01::models::products::unions::ProductCreate,
    ) -> crate::v2027_01::models::products::ProductsCreate<'a, ClientService> {
        crate::v2027_01::models::products::ProductsCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete a product.
    ///
    /// Only products without orders, subscriptions, trials or discounts can be
    /// deleted. Products that are in use can only be archived.
    ///
    /// **Scopes**: `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn delete(
        &self,
        id: crate::v2027_01::models::common::ids::ProductId,
    ) -> crate::v2027_01::models::products::ProductsDelete<'a, ClientService> {
        crate::v2027_01::models::products::ProductsDelete {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a product by ID.
    ///
    /// **Scopes**: `products:read` `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2027_01::models::common::ids::ProductId,
    ) -> crate::v2027_01::models::products::ProductsGet<'a, ClientService> {
        crate::v2027_01::models::products::ProductsGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a product by external ID.
    ///
    /// **Scopes**: `products:read` `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get_external(
        &self,
        external_id: String,
    ) -> crate::v2027_01::models::products::ProductsGetExternal<'a, ClientService> {
        crate::v2027_01::models::products::ProductsGetExternal {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            external_id,
        }
    }

    /// List products.
    ///
    /// **Scopes**: `products:read` `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::models::products::ProductsList<'a, ClientService> {
        crate::v2027_01::models::products::ProductsList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update a product.
    ///
    /// **Scopes**: `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, open-world
    pub fn update(
        &self,
        id: crate::v2027_01::models::common::ids::ProductId,
        payload: crate::v2027_01::models::products::types::ProductUpdate,
    ) -> crate::v2027_01::models::products::ProductsUpdate<'a, ClientService> {
        crate::v2027_01::models::products::ProductsUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }

    /// Update benefits granted by a product.
    ///
    /// **Scopes**: `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, open-world
    pub fn update_benefits(
        &self,
        id: crate::v2027_01::models::common::ids::ProductId,
        payload: crate::v2027_01::models::products::types::ProductBenefitsUpdate,
    ) -> crate::v2027_01::models::products::ProductsUpdateBenefits<'a, ClientService> {
        crate::v2027_01::models::products::ProductsUpdateBenefits {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
