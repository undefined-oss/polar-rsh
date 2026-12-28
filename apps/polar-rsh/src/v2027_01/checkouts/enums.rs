//! Enumerations of the `checkouts` resource.
use serde::{Deserialize, Serialize};
/// An enumeration of the `checkouts` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum BillingAddressFieldMode {
    #[serde(rename = "required")]
    Required,
    #[serde(rename = "optional")]
    Optional,
    #[serde(rename = "disabled")]
    Disabled,
}
impl BillingAddressFieldMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Required => "required",
            Self::Optional => "optional",
            Self::Disabled => "disabled",
        }
    }
}
impl ::std::fmt::Display for BillingAddressFieldMode {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for BillingAddressFieldMode {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `checkouts` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum CheckoutSortProperty {
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "expires_at")]
    ExpiresAt,
    #[serde(rename = "status")]
    Status,
}
impl CheckoutSortProperty {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CreatedAt => "created_at",
            Self::ExpiresAt => "expires_at",
            Self::Status => "status",
        }
    }
}
impl ::std::fmt::Display for CheckoutSortProperty {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for CheckoutSortProperty {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `checkouts` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum CheckoutStatus {
    #[serde(rename = "open")]
    Open,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "confirmed")]
    Confirmed,
    #[serde(rename = "succeeded")]
    Succeeded,
    #[serde(rename = "failed")]
    Failed,
}
impl CheckoutStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Expired => "expired",
            Self::Confirmed => "confirmed",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }
}
impl ::std::fmt::Display for CheckoutStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for CheckoutStatus {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `checkouts` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum OrganizationPaymentUnavailableReason {
    #[serde(rename = "test_mode")]
    TestMode,
    #[serde(rename = "denied")]
    Denied,
    #[serde(rename = "unavailable")]
    Unavailable,
}
impl OrganizationPaymentUnavailableReason {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::TestMode => "test_mode",
            Self::Denied => "denied",
            Self::Unavailable => "unavailable",
        }
    }
}
impl ::std::fmt::Display for OrganizationPaymentUnavailableReason {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for OrganizationPaymentUnavailableReason {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `checkouts` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum UcpStripePaymentHandlerConfigEnvironment {
    #[serde(rename = "testmode")]
    Testmode,
    #[serde(rename = "livemode")]
    Livemode,
}
impl UcpStripePaymentHandlerConfigEnvironment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Testmode => "testmode",
            Self::Livemode => "livemode",
        }
    }
}
impl ::std::fmt::Display for UcpStripePaymentHandlerConfigEnvironment {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for UcpStripePaymentHandlerConfigEnvironment {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
