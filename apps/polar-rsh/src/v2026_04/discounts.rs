//! Operations and data types for the `discounts` resource.
//!
//! The entry point is [`Discounts`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.discounts().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a discount.
//! - [`delete`](delete) — Delete a discount.
//! - [`get`](get) — Get a discount by ID.
//! - [`list`](list) — List discounts.
//! - [`update`](update) — Update a discount.
pub mod create;
pub mod delete;
pub mod enums;
pub mod get;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{create::*, delete::*, get::*, list::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Discounts<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Discounts<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a discount.
    ///
    /// **Scopes**: `discounts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2026_04::discounts::unions::DiscountCreate,
    ) -> crate::v2026_04::discounts::DiscountsCreate<'a, ClientService> {
        crate::v2026_04::discounts::DiscountsCreate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete a discount.
    ///
    /// **Scopes**: `discounts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn delete(
        &self,
        id: crate::v2026_04::common::ids::DiscountId,
    ) -> crate::v2026_04::discounts::DiscountsDelete<'a, ClientService> {
        crate::v2026_04::discounts::DiscountsDelete {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a discount by ID.
    ///
    /// **Scopes**: `discounts:read` `discounts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_04::common::ids::DiscountId,
    ) -> crate::v2026_04::discounts::DiscountsGet<'a, ClientService> {
        crate::v2026_04::discounts::DiscountsGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List discounts.
    ///
    /// **Scopes**: `discounts:read` `discounts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::discounts::DiscountsList<'a, ClientService> {
        crate::v2026_04::discounts::DiscountsList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update a discount.
    ///
    /// **Scopes**: `discounts:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2026_04::common::ids::DiscountId,
        payload: crate::v2026_04::discounts::types::DiscountUpdate,
    ) -> crate::v2026_04::discounts::DiscountsUpdate<'a, ClientService> {
        crate::v2026_04::discounts::DiscountsUpdate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
