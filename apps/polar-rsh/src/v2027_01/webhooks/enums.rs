//! Enumerations of the `webhooks` resource.
use serde::{Deserialize, Serialize};
/// The API version that'll be used in event payloads.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize, Default,
)]
pub enum WebhookEndpointCreateApiVersion {
    #[serde(rename = "2026-04")]
    Value2026Minus04,
    #[default]
    #[serde(rename = "2026-10")]
    Value2026Minus10,
    #[serde(rename = "2027-01")]
    Value2027Minus01,
}
impl WebhookEndpointCreateApiVersion {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Value2026Minus04 => "2026-04",
            Self::Value2026Minus10 => "2026-10",
            Self::Value2027Minus01 => "2027-01",
        }
    }
}
impl ::std::fmt::Display for WebhookEndpointCreateApiVersion {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for WebhookEndpointCreateApiVersion {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// The format of the webhook payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum WebhookEndpointCreateFormat {
    #[serde(rename = "raw")]
    Raw,
    #[serde(rename = "discord")]
    Discord,
    #[serde(rename = "slack")]
    Slack,
}
impl WebhookEndpointCreateFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Discord => "discord",
            Self::Slack => "slack",
        }
    }
}
impl ::std::fmt::Display for WebhookEndpointCreateFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for WebhookEndpointCreateFormat {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// The API version that'll be used in event payloads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum WebhookEndpointUpdateApiVersion {
    #[serde(rename = "2026-04")]
    Value2026Minus04,
    #[serde(rename = "2026-10")]
    Value2026Minus10,
    #[serde(rename = "2027-01")]
    Value2027Minus01,
}
impl WebhookEndpointUpdateApiVersion {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Value2026Minus04 => "2026-04",
            Self::Value2026Minus10 => "2026-10",
            Self::Value2027Minus01 => "2027-01",
        }
    }
}
impl ::std::fmt::Display for WebhookEndpointUpdateApiVersion {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for WebhookEndpointUpdateApiVersion {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// The format of the webhook payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum WebhookEndpointUpdateFormat {
    #[serde(rename = "raw")]
    Raw,
    #[serde(rename = "discord")]
    Discord,
    #[serde(rename = "slack")]
    Slack,
}
impl WebhookEndpointUpdateFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Discord => "discord",
            Self::Slack => "slack",
        }
    }
}
impl ::std::fmt::Display for WebhookEndpointUpdateFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for WebhookEndpointUpdateFormat {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `webhooks` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum WebhookFormat {
    #[serde(rename = "raw")]
    Raw,
    #[serde(rename = "discord")]
    Discord,
    #[serde(rename = "slack")]
    Slack,
    #[serde(rename = "mcp")]
    Mcp,
}
impl WebhookFormat {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Raw => "raw",
            Self::Discord => "discord",
            Self::Slack => "slack",
            Self::Mcp => "mcp",
        }
    }
}
impl ::std::fmt::Display for WebhookFormat {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for WebhookFormat {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `webhooks` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum WebhooksListWebhookDeliveriesHttpCodeClass {
    #[serde(rename = "2xx")]
    Value2xx,
    #[serde(rename = "3xx")]
    Value3xx,
    #[serde(rename = "4xx")]
    Value4xx,
    #[serde(rename = "5xx")]
    Value5xx,
}
impl WebhooksListWebhookDeliveriesHttpCodeClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Value2xx => "2xx",
            Self::Value3xx => "3xx",
            Self::Value4xx => "4xx",
            Self::Value5xx => "5xx",
        }
    }
}
impl ::std::fmt::Display for WebhooksListWebhookDeliveriesHttpCodeClass {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for WebhooksListWebhookDeliveriesHttpCodeClass {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
