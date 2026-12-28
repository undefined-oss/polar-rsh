//! Operations and data types for the `orders` resource.
//!
//! The entry point is [`CustomerPortalOrders`], reached through the accessors
//! on [`PolarClient`](super::super::client::PolarClient), for example
//! `client.customer_portal().orders().generate_invoice()`.
//!
//! # Operations
//!
//! - [`generate_invoice`](generate_invoice) — Trigger generation of an order's
//!   invoice.
//! - [`get`](get) — Get an order by ID for the authenticated customer.
//! - [`invoice`](invoice) — Get an order's invoice data.
//! - [`list`](list) — List orders of the authenticated customer.
//! - [`receipt`](receipt) — Get a presigned URL to download an order's receipt
//!   PDF.
//! - [`update`](update) — Update an order for the authenticated customer.
pub mod generate_invoice;
pub mod get;
pub mod invoice;
pub mod list;
pub mod receipt;
pub mod update;
pub use self::{generate_invoice::*, get::*, invoice::*, list::*, receipt::*, update::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct CustomerPortalOrders<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> CustomerPortalOrders<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Trigger generation of an order's invoice.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    pub fn generate_invoice(
        &self,
        id: crate::v2026_04::common::ids::OrderId,
    ) -> crate::v2026_04::customer_portal::orders::CustomerPortalOrdersGenerateInvoice<
        'a,
        ClientService,
    > {
        crate::v2026_04::customer_portal::orders::CustomerPortalOrdersGenerateInvoice {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// Get an order by ID for the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    pub fn get(
        &self,
        id: crate::v2026_04::common::ids::OrderId,
    ) -> crate::v2026_04::customer_portal::orders::CustomerPortalOrdersGet<'a, ClientService> {
        crate::v2026_04::customer_portal::orders::CustomerPortalOrdersGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// Get an order's invoice data.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    ///
    /// > **Note**: The invoice must be generated first before it can be retrieved. You should call the [`POST /v1/customer-portal/orders/{id}/invoice`](https://docs.polar.sh/api-reference/customer_portal/generate-order-invoice) endpoint to generate the invoice.
    /// >
    /// > If the invoice is not generated, you will receive a `404` error.
    pub fn invoice(
        &self,
        id: crate::v2026_04::common::ids::OrderId,
    ) -> crate::v2026_04::customer_portal::orders::CustomerPortalOrdersInvoice<'a, ClientService>
    {
        crate::v2026_04::customer_portal::orders::CustomerPortalOrdersInvoice {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List orders of the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    pub fn list(
        &self,
    ) -> crate::v2026_04::customer_portal::orders::CustomerPortalOrdersList<'a, ClientService> {
        crate::v2026_04::customer_portal::orders::CustomerPortalOrdersList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Get a presigned URL to download an order's receipt PDF.
    ///
    /// **Scopes**: `customer_portal:read` `customer_portal:write`
    pub fn receipt(
        &self,
        id: crate::v2026_04::common::ids::OrderId,
    ) -> crate::v2026_04::customer_portal::orders::CustomerPortalOrdersReceipt<'a, ClientService>
    {
        crate::v2026_04::customer_portal::orders::CustomerPortalOrdersReceipt {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// Update an order for the authenticated customer.
    ///
    /// **Scopes**: `customer_portal:write`
    pub fn update(
        &self,
        id: crate::v2026_04::common::ids::OrderId,
        payload: crate::v2026_04::orders::types::CustomerOrderUpdate,
    ) -> crate::v2026_04::customer_portal::orders::CustomerPortalOrdersUpdate<'a, ClientService>
    {
        crate::v2026_04::customer_portal::orders::CustomerPortalOrdersUpdate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
