pub mod create_endpoint;
pub mod delete_endpoint;
pub mod enums;
pub mod get_endpoint;
pub mod list_deliveries;
pub mod list_endpoints;
pub mod newtypes;
pub mod redeliver_event;
pub mod reset_endpoint_secret;
pub mod types;
pub mod update_endpoint;
pub use self::{
    create_endpoint::*, delete_endpoint::*, enums::*, get_endpoint::*, list_deliveries::*,
    list_endpoints::*, newtypes::*, redeliver_event::*, reset_endpoint_secret::*, types::*,
    update_endpoint::*,
};
pub struct PlatformWebhooks<'a, ClientService> {
    client: &'a crate::v2027_01::client::PolarClient<ClientService>,
}
impl<'a, ClientService> PlatformWebhooks<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2027_01::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Subscribe to events from all organizations managed by this platform.
    ///
    /// Save the signing secret. You can only retrieve it when creating the
    /// endpoint or rotating the secret.
    ///
    /// **Scopes**: `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn create_endpoint(
        &self,
        payload: crate::v2027_01::models::platform_webhooks::types::PlatformWebhookEndpointCreate,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksCreateEndpoint<'a, ClientService>
    {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksCreateEndpoint {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete a platform webhook endpoint.
    ///
    /// **Scopes**: `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn delete_endpoint(
        &self,
        id: crate::v2027_01::models::common::ids::EndpointId,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksDeleteEndpoint<'a, ClientService>
    {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksDeleteEndpoint {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a platform webhook endpoint by ID.
    ///
    /// **Scopes**: `platform:webhooks:read` `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn get_endpoint(
        &self,
        id: crate::v2027_01::models::common::ids::EndpointId,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksGetEndpoint<'a, ClientService>
    {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksGetEndpoint {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// List delivery attempts to platform-owned endpoints.
    ///
    /// **Scopes**: `platform:webhooks:read` `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn list_deliveries(
        &self,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksListDeliveries<'a, ClientService>
    {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksListDeliveries {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// List webhook endpoints owned by the platform.
    ///
    /// **Scopes**: `platform:webhooks:read` `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn list_endpoints(
        &self,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksListEndpoints<'a, ClientService>
    {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksListEndpoints {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Schedule a platform webhook event for redelivery.
    ///
    /// **Scopes**: `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn redeliver_event(
        &self,
        id: crate::v2027_01::models::common::ids::EventId,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksRedeliverEvent<'a, ClientService>
    {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksRedeliverEvent {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Rotate the signing secret for a platform webhook endpoint.
    ///
    /// **Scopes**: `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn reset_endpoint_secret(
        &self,
        id: crate::v2027_01::models::common::ids::EndpointId,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksResetEndpointSecret<
        'a,
        ClientService,
    > {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksResetEndpointSecret {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
        }
    }

    /// Update a platform webhook endpoint.
    ///
    /// **Scopes**: `platform:webhooks:write`
    ///
    /// **Token subjects**: `Platform`
    pub fn update_endpoint(
        &self,
        id: crate::v2027_01::models::common::ids::EndpointId,
        payload: crate::v2027_01::models::platform_webhooks::types::PlatformWebhookEndpointUpdate,
    ) -> crate::v2027_01::models::platform_webhooks::PlatformWebhooksUpdateEndpoint<'a, ClientService>
    {
        crate::v2027_01::models::platform_webhooks::PlatformWebhooksUpdateEndpoint {
            client: self.client,
            options: crate::v2027_01::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
