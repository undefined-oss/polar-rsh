//! Data types of the `platform_webhooks` resource.
/// Required fields accepted by
/// [`PlatformWebhookEndpoint::new`](PlatformWebhookEndpoint::new).
#[derive(Debug, Clone)]
pub struct PlatformWebhookEndpointRequired {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::EndpointId,
    /// The platform that owns the endpoint.
    pub platform_id: crate::v2027_01::common::ids::PlatformId,
    /// The URL where the webhook events will be sent.
    pub url: String,
    /// The name of the endpoint.
    pub name: Option<String>,
    /// The API version used for event payloads.
    pub api_version: String,
    /// The events that will trigger the webhook.
    pub events: Vec<crate::v2027_01::common::enums::WebhookEventType>,
    /// Whether the endpoint receives events.
    pub enabled: bool,
}
/// A data type of the `platform_webhooks` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct PlatformWebhookEndpoint {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::EndpointId,
    /// The platform that owns the endpoint.
    pub platform_id: crate::v2027_01::common::ids::PlatformId,
    /// The URL where the webhook events will be sent.
    pub url: String,
    /// The name of the endpoint.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub name: Option<String>,
    /// The API version used for event payloads.
    pub api_version: String,
    pub format: monostate::MustBe!("raw"),
    /// The events that will trigger the webhook.
    pub events: Vec<crate::v2027_01::common::enums::WebhookEventType>,
    /// Whether the endpoint receives events.
    pub enabled: bool,
}
#[allow(clippy::type_complexity)]
impl PlatformWebhookEndpoint {
    pub fn new(required: PlatformWebhookEndpointRequired) -> Self {
        Self {
            created_at: required.created_at,
            modified_at: required.modified_at,
            id: required.id,
            platform_id: required.platform_id,
            url: required.url,
            name: required.name,
            api_version: required.api_version,
            format: Default::default(),
            events: required.events,
            enabled: required.enabled,
        }
    }
}
/// Required fields accepted by
/// [`PlatformWebhookEndpointCreate::new`](PlatformWebhookEndpointCreate::new).
#[derive(Debug, Clone)]
pub struct PlatformWebhookEndpointCreateRequired {
    /// The URL where the webhook events will be sent.
    pub url: crate::v2027_01::platform_webhooks::newtypes::PlatformWebhookEndpointUrl,
    /// The events that will trigger the webhook.
    pub events: Vec<crate::v2027_01::common::enums::WebhookEventType>,
}
/// A data type of the `platform_webhooks` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct PlatformWebhookEndpointCreate {
    /// The URL where the webhook events will be sent.
    pub url: crate::v2027_01::platform_webhooks::newtypes::PlatformWebhookEndpointUrl,
    /// A name for the endpoint.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub name: presence_rs::Presence<String>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub format: Option<monostate::MustBe!("raw")>,
    /// The events that will trigger the webhook.
    pub events: Vec<crate::v2027_01::common::enums::WebhookEventType>,
}
#[allow(clippy::type_complexity)]
impl PlatformWebhookEndpointCreate {
    pub fn new(required: PlatformWebhookEndpointCreateRequired) -> Self {
        Self {
            url: required.url,
            name: presence_rs::Presence::Absent,
            format: None,
            events: required.events,
        }
    }

    /// A name for the endpoint.
    #[allow(clippy::should_implement_trait)]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = presence_rs::Presence::Some(value.into());
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn format(mut self, value: monostate::MustBe!("raw")) -> Self {
        self.format = Some(value);
        self
    }
}
/// A data type of the `platform_webhooks` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct PlatformWebhookEndpointUpdate {
    /// The URL where the webhook events will be sent.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub url: Option<crate::v2027_01::platform_webhooks::newtypes::PlatformWebhookEndpointUrl>,
    /// Set to null to clear the name.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub name: presence_rs::Presence<String>,
    /// The events that will trigger the webhook.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub events: Option<Vec<crate::v2027_01::common::enums::WebhookEventType>>,
    /// Whether the endpoint receives events.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub enabled: Option<bool>,
}
#[allow(clippy::type_complexity)]
impl PlatformWebhookEndpointUpdate {
    pub fn new() -> Self {
        Self::default()
    }

    /// The URL where the webhook events will be sent.
    #[allow(clippy::should_implement_trait)]
    pub fn url(
        mut self,
        value: crate::v2027_01::platform_webhooks::newtypes::PlatformWebhookEndpointUrl,
    ) -> Self {
        self.url = Some(value);
        self
    }

    /// Set to null to clear the name.
    #[allow(clippy::should_implement_trait)]
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = presence_rs::Presence::Some(value.into());
        self
    }

    /// The events that will trigger the webhook.
    #[allow(clippy::should_implement_trait)]
    pub fn events(mut self, value: Vec<crate::v2027_01::common::enums::WebhookEventType>) -> Self {
        self.events = Some(value);
        self
    }

    /// Whether the endpoint receives events.
    #[allow(clippy::should_implement_trait)]
    pub fn enabled(mut self, value: bool) -> Self {
        self.enabled = Some(value);
        self
    }
}
/// Required fields accepted by
/// [`PlatformWebhookEndpointWithSecret::new`](PlatformWebhookEndpointWithSecret::new).
#[derive(Debug, Clone)]
pub struct PlatformWebhookEndpointWithSecretRequired {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::PlatformWebhookEndpointWithSecretId,
    /// The platform that owns the endpoint.
    pub platform_id: crate::v2027_01::common::ids::PlatformId,
    /// The URL where the webhook events will be sent.
    pub url: String,
    /// The name of the endpoint.
    pub name: Option<String>,
    /// The API version used for event payloads.
    pub api_version: String,
    /// The events that will trigger the webhook.
    pub events: Vec<crate::v2027_01::common::enums::WebhookEventType>,
    /// Whether the endpoint receives events.
    pub enabled: bool,
    /// The secret used to sign the webhook events.
    pub secret: String,
}
/// A data type of the `platform_webhooks` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct PlatformWebhookEndpointWithSecret {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::PlatformWebhookEndpointWithSecretId,
    /// The platform that owns the endpoint.
    pub platform_id: crate::v2027_01::common::ids::PlatformId,
    /// The URL where the webhook events will be sent.
    pub url: String,
    /// The name of the endpoint.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub name: Option<String>,
    /// The API version used for event payloads.
    pub api_version: String,
    pub format: monostate::MustBe!("raw"),
    /// The events that will trigger the webhook.
    pub events: Vec<crate::v2027_01::common::enums::WebhookEventType>,
    /// Whether the endpoint receives events.
    pub enabled: bool,
    /// The secret used to sign the webhook events.
    pub secret: String,
}
#[allow(clippy::type_complexity)]
impl PlatformWebhookEndpointWithSecret {
    pub fn new(required: PlatformWebhookEndpointWithSecretRequired) -> Self {
        Self {
            created_at: required.created_at,
            modified_at: required.modified_at,
            id: required.id,
            platform_id: required.platform_id,
            url: required.url,
            name: required.name,
            api_version: required.api_version,
            format: Default::default(),
            events: required.events,
            enabled: required.enabled,
            secret: required.secret,
        }
    }
}
