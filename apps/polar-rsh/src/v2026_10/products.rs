//! Operations and data types for the `products` resource.
//!
//! The entry point is [`Products`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.products().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a product.
//! - [`delete`](delete) — Delete a product.
//! - [`get`](get) — Get a product by ID.
//! - [`list`](list) — List products.
//! - [`update`](update) — Update a product.
//! - [`update_benefits`](update_benefits) — Update benefits granted by a
//!   product.
pub mod create;
pub mod delete;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub mod update_benefits;
pub use self::{create::*, delete::*, get::*, list::*, update::*, update_benefits::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Products<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Products<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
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
        payload: crate::v2026_10::products::unions::ProductCreate,
    ) -> crate::v2026_10::products::ProductsCreate<'a, ClientService> {
        crate::v2026_10::products::ProductsCreate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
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
        id: crate::v2026_10::common::ids::ProductId,
    ) -> crate::v2026_10::products::ProductsDelete<'a, ClientService> {
        crate::v2026_10::products::ProductsDelete {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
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
        id: crate::v2026_10::common::ids::ProductId,
    ) -> crate::v2026_10::products::ProductsGet<'a, ClientService> {
        crate::v2026_10::products::ProductsGet {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// List products.
    ///
    /// **Scopes**: `products:read` `products:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_10::products::ProductsList<'a, ClientService> {
        crate::v2026_10::products::ProductsList {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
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
        id: crate::v2026_10::common::ids::ProductId,
        payload: crate::v2026_10::products::types::ProductUpdate,
    ) -> crate::v2026_10::products::ProductsUpdate<'a, ClientService> {
        crate::v2026_10::products::ProductsUpdate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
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
        id: crate::v2026_10::common::ids::ProductId,
        payload: crate::v2026_10::products::types::ProductBenefitsUpdate,
    ) -> crate::v2026_10::products::ProductsUpdateBenefits<'a, ClientService> {
        crate::v2026_10::products::ProductsUpdateBenefits {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
