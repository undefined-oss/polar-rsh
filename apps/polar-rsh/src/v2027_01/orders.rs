//! Operations and data types for the `orders` resource.
//!
//! The entry point is [`Orders`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.orders().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a draft order for an off-session charge
//!   against a saved payment
//! - [`export`](export) — Export orders as a CSV file.
//! - [`finalize`](finalize) — Finalize a draft order and synchronously attempt
//!   an off-session charge.
//! - [`generate_invoice`](generate_invoice) — Trigger generation of an order's
//!   invoice.
//! - [`get`](get) — Get an order by ID.
//! - [`invoice`](invoice) — Get an order's invoice data.
//! - [`list`](list) — List orders.
//! - [`receipt`](receipt) — Get a presigned URL to download an order's receipt
//!   PDF.
//! - [`update`](update) — Update an order.
pub mod create;
pub mod enums;
pub mod export;
pub mod finalize;
pub mod generate_invoice;
pub mod get;
pub mod invoice;
pub mod list;
pub mod newtypes;
pub mod receipt;
pub mod types;
pub mod unions;
pub mod update;
pub use self::{
    create::*, export::*, finalize::*, generate_invoice::*, get::*, invoice::*, list::*,
    receipt::*, update::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Orders<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Orders<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a draft order for an off-session charge against a saved payment
    /// method. The order is created with `status=draft` and no invoice number;
    /// call `POST /v1/orders/{id}/finalize` to attempt the charge.
    ///
    /// Reference the customer by `customer_id` or `external_customer_id`, and
    /// the product by `product_id` or `external_product_id`.
    ///
    /// The organization must have the `off_session_charges_enabled` feature
    /// flag.
    ///
    /// **Scopes**: `orders:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2027_01::orders::unions::OrdersCreateRequestUnion,
    ) -> crate::v2027_01::orders::OrdersCreate<'a, ClientService> {
        crate::v2027_01::orders::OrdersCreate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Export orders as a CSV file.
    ///
    /// **Scopes**: `orders:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn export(&self) -> crate::v2027_01::orders::OrdersExport<'a, ClientService> {
        crate::v2027_01::orders::OrdersExport {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Finalize a draft order and synchronously attempt an off-session charge.
    ///
    /// On success, the order transitions to `paid` and benefit grants fire
    /// before the response returns. On failure (decline, missing payment
    /// method, SCA challenge), the order stays in `draft` and a 4xx error is
    /// returned.
    ///
    /// If the charge requires customer authentication
    /// (`PaymentActionRequired`), send the customer to `https://polar.sh/<org-slug>/portal/orders/<order-id>/pay`
    /// (`https://sandbox.polar.sh/...` in the sandbox) to authenticate and pay it in
    /// the customer portal.
    ///
    /// The request fails with 412 if the order is not in `draft` status.
    ///
    /// **Scopes**: `orders:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, open-world
    pub fn finalize(
        &self,
        id: crate::v2027_01::common::ids::OrderId,
    ) -> crate::v2027_01::orders::OrdersFinalize<'a, ClientService> {
        crate::v2027_01::orders::OrdersFinalize {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload: None,
            id,
        }
    }

    /// Trigger generation of an order's invoice.
    ///
    /// **Scopes**: `orders:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn generate_invoice(
        &self,
        id: crate::v2027_01::common::ids::OrderId,
    ) -> crate::v2027_01::orders::OrdersGenerateInvoice<'a, ClientService> {
        crate::v2027_01::orders::OrdersGenerateInvoice {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get an order by ID.
    ///
    /// **Scopes**: `orders:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2027_01::common::ids::OrderId,
    ) -> crate::v2027_01::orders::OrdersGet<'a, ClientService> {
        crate::v2027_01::orders::OrdersGet {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get an order's invoice data.
    ///
    /// **Scopes**: `orders:read`
    ///
    /// > **Note**: The invoice must be generated first before it can be retrieved. You should call the [`POST /v1/orders/{id}/invoice`](https://docs.polar.sh/api-reference/orders/generate-order-invoice) endpoint to generate the invoice.
    /// >
    /// > If the invoice is not generated, you will receive a `404` error.
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn invoice(
        &self,
        id: crate::v2027_01::common::ids::OrderId,
    ) -> crate::v2027_01::orders::OrdersInvoice<'a, ClientService> {
        crate::v2027_01::orders::OrdersInvoice {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// List orders.
    ///
    /// **Scopes**: `orders:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2027_01::orders::OrdersList<'a, ClientService> {
        crate::v2027_01::orders::OrdersList {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Get a presigned URL to download an order's receipt PDF.
    ///
    /// **Scopes**: `orders:read`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn receipt(
        &self,
        id: crate::v2027_01::common::ids::OrderId,
    ) -> crate::v2027_01::orders::OrdersReceipt<'a, ClientService> {
        crate::v2027_01::orders::OrdersReceipt {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Update an order.
    ///
    /// **Scopes**: `orders:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2027_01::common::ids::OrderId,
        payload: crate::v2027_01::orders::types::OrderUpdate,
    ) -> crate::v2027_01::orders::OrdersUpdate<'a, ClientService> {
        crate::v2027_01::orders::OrdersUpdate {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
