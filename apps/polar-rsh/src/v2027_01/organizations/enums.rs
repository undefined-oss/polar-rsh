//! Enumerations of the `organizations` resource.
use serde::{Deserialize, Serialize};
/// An enumeration of the `organizations` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum OrganizationDetailsInputSwitchingFrom {
    #[serde(rename = "paddle")]
    Paddle,
    #[serde(rename = "lemon_squeezy")]
    LemonSqueezy,
    #[serde(rename = "gumroad")]
    Gumroad,
    #[serde(rename = "stripe")]
    Stripe,
    #[serde(rename = "other")]
    Other,
}
impl OrganizationDetailsInputSwitchingFrom {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Paddle => "paddle",
            Self::LemonSqueezy => "lemon_squeezy",
            Self::Gumroad => "gumroad",
            Self::Stripe => "stripe",
            Self::Other => "other",
        }
    }
}
impl ::std::fmt::Display for OrganizationDetailsInputSwitchingFrom {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for OrganizationDetailsInputSwitchingFrom {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `organizations` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum OrganizationSortProperty {
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "slug")]
    Slug,
    #[serde(rename = "name")]
    Name,
    #[serde(rename = "next_review_threshold")]
    NextReviewThreshold,
    #[serde(rename = "days_in_status")]
    DaysInStatus,
}
impl OrganizationSortProperty {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CreatedAt => "created_at",
            Self::Slug => "slug",
            Self::Name => "name",
            Self::NextReviewThreshold => "next_review_threshold",
            Self::DaysInStatus => "days_in_status",
        }
    }
}
impl ::std::fmt::Display for OrganizationSortProperty {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for OrganizationSortProperty {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `organizations` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum OrganizationStatus {
    #[serde(rename = "created")]
    Created,
    #[serde(rename = "review")]
    Review,
    #[serde(rename = "snoozed")]
    Snoozed,
    #[serde(rename = "denied")]
    Denied,
    #[serde(rename = "active")]
    Active,
    #[serde(rename = "blocked")]
    Blocked,
    #[serde(rename = "offboarding")]
    Offboarding,
    #[serde(rename = "offboarded")]
    Offboarded,
}
impl OrganizationStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Created => "created",
            Self::Review => "review",
            Self::Snoozed => "snoozed",
            Self::Denied => "denied",
            Self::Active => "active",
            Self::Blocked => "blocked",
            Self::Offboarding => "offboarding",
            Self::Offboarded => "offboarded",
        }
    }
}
impl ::std::fmt::Display for OrganizationStatus {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for OrganizationStatus {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `organizations` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum OrganizationSubscriptionSettingsInputProrationBehaviorAnyOf0 {
    #[serde(rename = "invoice")]
    Invoice,
    #[serde(rename = "prorate")]
    Prorate,
    #[serde(rename = "next_period")]
    NextPeriod,
}
impl OrganizationSubscriptionSettingsInputProrationBehaviorAnyOf0 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::Prorate => "prorate",
            Self::NextPeriod => "next_period",
        }
    }
}
impl ::std::fmt::Display for OrganizationSubscriptionSettingsInputProrationBehaviorAnyOf0 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for OrganizationSubscriptionSettingsInputProrationBehaviorAnyOf0 {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `organizations` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum OrganizationSubscriptionSettingsOutputProrationBehaviorAnyOf0 {
    #[serde(rename = "invoice")]
    Invoice,
    #[serde(rename = "prorate")]
    Prorate,
    #[serde(rename = "next_period")]
    NextPeriod,
}
impl OrganizationSubscriptionSettingsOutputProrationBehaviorAnyOf0 {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Invoice => "invoice",
            Self::Prorate => "prorate",
            Self::NextPeriod => "next_period",
        }
    }
}
impl ::std::fmt::Display for OrganizationSubscriptionSettingsOutputProrationBehaviorAnyOf0 {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for OrganizationSubscriptionSettingsOutputProrationBehaviorAnyOf0 {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
