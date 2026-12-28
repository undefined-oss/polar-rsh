//! Union types of the `organizations` resource.
/// A union type of the `organizations` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum OrganizationCreateLegalEntityAnyOf0Union {
    #[serde(rename = "individual")]
    Individual {},
    #[serde(rename = "company")]
    Company { registered_name: String },
}
/// Proration behavior applied when customer updates their subscription from the
/// portal.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum OrganizationProrationBehaviorUnion {
    SubscriptionProrationBehavior(crate::v2027_01::common::enums::SubscriptionProrationBehavior),
    Auto(monostate::MustBe!("auto")),
}
/// A union type of the `organizations` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum OrganizationSubscriptionSettingsInputProrationBehaviorUnion {
    String(
        crate::v2027_01::organizations::enums::OrganizationSubscriptionSettingsInputProrationBehaviorAnyOf0,
    ),
    Auto(monostate::MustBe!("auto")),
}
/// A union type of the `organizations` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum OrganizationSubscriptionSettingsOutputProrationBehaviorUnion {
    String(
        crate::v2027_01::organizations::enums::OrganizationSubscriptionSettingsOutputProrationBehaviorAnyOf0,
    ),
    Auto(monostate::MustBe!("auto")),
}
