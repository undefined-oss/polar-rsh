//! Operations and data types for the `customers` resource.
//!
//! The entry point is [`Customers`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.customers().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a customer.
//! - [`delete`](delete) — Delete a customer.
//! - [`delete_external`](delete_external) — Delete a customer by external ID.
//! - [`get`](get) — Get a customer by ID.
//! - [`get_external`](get_external) — Get a customer by external ID.
//! - [`get_state`](get_state) — Get a customer state by ID.
//! - [`get_state_external`](get_state_external) — Get a customer state by
//!   external ID.
//! - [`list`](list) — List customers.
//! - [`list_payment_methods`](list_payment_methods) — Get saved payment methods
//!   of a customer.
//! - [`list_payment_methods_external`](list_payment_methods_external) — Get
//!   saved payment methods of a customer by external ID.
//! - [`update`](update) — Update a customer.
//! - [`update_external`](update_external) — Update a customer by external ID.
pub mod create;
pub mod delete;
pub mod delete_external;
pub mod enums;
pub mod get;
pub mod get_external;
pub mod get_state;
pub mod get_state_external;
pub mod list;
pub mod list_payment_methods;
pub mod list_payment_methods_external;
pub mod members;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub mod update_external;
pub use self::{
    create::*, delete::*, delete_external::*, get::*, get_external::*, get_state::*,
    get_state_external::*, list::*, list_payment_methods::*, list_payment_methods_external::*,
    members::CustomersMembers, update::*, update_external::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Customers<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Customers<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a customer.
    ///
    /// Set `external_id` to the customer's ID in your system to look it up by
    /// that ID.
    ///
    /// **Scopes**: `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2026_04::customers::unions::CustomerCreate,
    ) -> crate::v2026_04::customers::CustomersCreate<'a, ClientService> {
        crate::v2026_04::customers::CustomersCreate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete a customer.
    ///
    /// This action cannot be undone and will immediately:
    /// - Cancel any active subscriptions for the customer
    /// - Revoke all their benefits
    /// - Clear any `external_id`
    ///
    /// Use it only in the context of deleting a user within your
    /// own service. Otherwise, use more granular API endpoints to cancel
    /// a specific subscription or revoke certain benefits.
    ///
    /// Note: The customers information will nonetheless be retained for
    /// historic orders and subscriptions.
    ///
    /// Set `anonymize=true` to also anonymize PII for GDPR compliance.
    ///
    /// **Scopes**: `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn delete(
        &self,
        id: crate::v2026_04::common::ids::CustomerId,
    ) -> crate::v2026_04::customers::CustomersDelete<'a, ClientService> {
        crate::v2026_04::customers::CustomersDelete {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
            id,
        }
    }

    /// Delete a customer by external ID.
    ///
    /// Immediately cancels any active subscriptions and revokes any active
    /// benefits.
    ///
    /// Set `anonymize=true` to also anonymize PII for GDPR compliance.
    ///
    /// **Scopes**: `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn delete_external(
        &self,
        external_id: String,
    ) -> crate::v2026_04::customers::CustomersDeleteExternal<'a, ClientService> {
        crate::v2026_04::customers::CustomersDeleteExternal {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
            external_id,
        }
    }

    /// Get a customer by ID.
    ///
    /// **Scopes**: `customers:read` `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_04::common::ids::CustomerId,
    ) -> crate::v2026_04::customers::CustomersGet<'a, ClientService> {
        crate::v2026_04::customers::CustomersGet {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a customer by external ID.
    ///
    /// **Scopes**: `customers:read` `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get_external(
        &self,
        external_id: String,
    ) -> crate::v2026_04::customers::CustomersGetExternal<'a, ClientService> {
        crate::v2026_04::customers::CustomersGetExternal {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            external_id,
        }
    }

    /// Get a customer state by ID.
    ///
    /// The customer state includes information about
    /// the customer's active subscriptions and benefits.
    ///
    /// It's the ideal endpoint to use when you need to get a full overview
    /// of a customer's status.
    ///
    /// **Scopes**: `customers:read` `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get_state(
        &self,
        id: crate::v2026_04::common::ids::CustomerId,
    ) -> crate::v2026_04::customers::CustomersGetState<'a, ClientService> {
        crate::v2026_04::customers::CustomersGetState {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a customer state by external ID.
    ///
    /// The customer state includes information about
    /// the customer's active subscriptions and benefits.
    ///
    /// It's the ideal endpoint to use when you need to get a full overview
    /// of a customer's status.
    ///
    /// **Scopes**: `customers:read` `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get_state_external(
        &self,
        external_id: String,
    ) -> crate::v2026_04::customers::CustomersGetStateExternal<'a, ClientService> {
        crate::v2026_04::customers::CustomersGetStateExternal {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            external_id,
        }
    }

    /// List customers.
    ///
    /// **Scopes**: `customers:read` `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::customers::CustomersList<'a, ClientService> {
        crate::v2026_04::customers::CustomersList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Get saved payment methods of a customer.
    ///
    /// **Scopes**: `customers:read` `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list_payment_methods(
        &self,
        id: crate::v2026_04::common::ids::CustomerId,
    ) -> crate::v2026_04::customers::CustomersListPaymentMethods<'a, ClientService> {
        crate::v2026_04::customers::CustomersListPaymentMethods {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
            id,
        }
    }

    /// Get saved payment methods of a customer by external ID.
    ///
    /// **Scopes**: `customers:read` `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list_payment_methods_external(
        &self,
        external_id: String,
    ) -> crate::v2026_04::customers::CustomersListPaymentMethodsExternal<'a, ClientService> {
        crate::v2026_04::customers::CustomersListPaymentMethodsExternal {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
            external_id,
        }
    }

    /// Update a customer.
    ///
    /// **Scopes**: `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn update(
        &self,
        id: crate::v2026_04::common::ids::CustomerId,
        payload: crate::v2026_04::customers::types::CustomerUpdate,
    ) -> crate::v2026_04::customers::CustomersUpdate<'a, ClientService> {
        crate::v2026_04::customers::CustomersUpdate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }

    /// Update a customer by external ID.
    ///
    /// **Scopes**: `customers:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn update_external(
        &self,
        external_id: String,
        payload: crate::v2026_04::customers::types::CustomerUpdateExternalId,
    ) -> crate::v2026_04::customers::CustomersUpdateExternal<'a, ClientService> {
        crate::v2026_04::customers::CustomersUpdateExternal {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            external_id,
            payload,
        }
    }

    /// Access the child [`CustomersMembers`](members::CustomersMembers)
    /// resource.
    pub fn members(
        &self,
    ) -> crate::v2026_04::customers::members::CustomersMembers<'a, ClientService> {
        crate::v2026_04::customers::members::CustomersMembers::new(self.client)
    }
}
