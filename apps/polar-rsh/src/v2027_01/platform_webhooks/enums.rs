//! Enumerations of the `platform_webhooks` resource.
use serde::{Deserialize, Serialize};
/// An enumeration of the `platform_webhooks` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum PlatformWebhooksListDeliveriesHttpCodeClass {
    #[serde(rename = "2xx")]
    Value2xx,
    #[serde(rename = "3xx")]
    Value3xx,
    #[serde(rename = "4xx")]
    Value4xx,
    #[serde(rename = "5xx")]
    Value5xx,
}
impl PlatformWebhooksListDeliveriesHttpCodeClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Value2xx => "2xx",
            Self::Value3xx => "3xx",
            Self::Value4xx => "4xx",
            Self::Value5xx => "5xx",
        }
    }
}
impl ::std::fmt::Display for PlatformWebhooksListDeliveriesHttpCodeClass {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for PlatformWebhooksListDeliveriesHttpCodeClass {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
