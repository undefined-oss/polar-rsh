//! Validated scalar values of the `platform_webhooks` resource.
/// The URL where the webhook events will be sent.
#[derive(
    Debug,
    Clone,
    PartialEq,
    PartialOrd,
    Eq,
    Ord,
    Hash,
    serde::Serialize,
    derive_more::Display,
    derive_more::Deref,
)]
#[serde(transparent)]
pub struct PlatformWebhookEndpointUrl(url::Url);
/// Validation errors rejected by [`PlatformWebhookEndpointUrl`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PlatformWebhookEndpointUrlValidationError {
    #[error("must contain at least 1 characters")]
    TooShort,
    #[error("must contain at most 2083 characters")]
    TooLong,
}
impl PlatformWebhookEndpointUrl {
    /// Validate a value.
    pub fn try_new(value: url::Url) -> Result<Self, PlatformWebhookEndpointUrlValidationError> {
        Self::try_from(value)
    }

    /// Take the underlying value.
    pub fn into_inner(self) -> url::Url {
        self.0
    }
}
impl TryFrom<url::Url> for PlatformWebhookEndpointUrl {
    type Error = PlatformWebhookEndpointUrlValidationError;

    fn try_from(value: url::Url) -> Result<Self, Self::Error> {
        let length = value.as_str().chars().count() as u64;
        if length < 1u64 {
            return Err(PlatformWebhookEndpointUrlValidationError::TooShort);
        }
        if length > 2083u64 {
            return Err(PlatformWebhookEndpointUrlValidationError::TooLong);
        }
        Ok(Self(value))
    }
}
impl From<PlatformWebhookEndpointUrl> for url::Url {
    fn from(value: PlatformWebhookEndpointUrl) -> Self {
        value.0
    }
}
impl<'de> serde::Deserialize<'de> for PlatformWebhookEndpointUrl {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = <url::Url as serde::Deserialize>::deserialize(deserializer)?;
        Self::try_from(value).map_err(serde::de::Error::custom)
    }
}
impl AsRef<url::Url> for PlatformWebhookEndpointUrl {
    fn as_ref(&self) -> &url::Url {
        &self.0
    }
}
