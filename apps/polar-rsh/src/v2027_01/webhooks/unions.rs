//! Webhook event payloads.
/// A union type of the `webhooks` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitGrantWebhook {
    BenefitGrantDiscordWebhook(crate::v2027_01::webhooks::types::BenefitGrantDiscordWebhook),
    BenefitGrantCustomWebhook(crate::v2027_01::webhooks::types::BenefitGrantCustomWebhook),
    BenefitGrantGitHubRepositoryWebhook(
        crate::v2027_01::webhooks::types::BenefitGrantGitHubRepositoryWebhook,
    ),
    BenefitGrantDownloadablesWebhook(
        crate::v2027_01::webhooks::types::BenefitGrantDownloadablesWebhook,
    ),
    BenefitGrantLicenseKeysWebhook(
        crate::v2027_01::webhooks::types::BenefitGrantLicenseKeysWebhook,
    ),
    BenefitGrantMeterCreditWebhook(
        crate::v2027_01::webhooks::types::BenefitGrantMeterCreditWebhook,
    ),
    BenefitGrantFeatureFlagWebhook(
        crate::v2027_01::webhooks::types::BenefitGrantFeatureFlagWebhook,
    ),
    BenefitGrantSlackSharedChannelWebhook(
        crate::v2027_01::webhooks::types::BenefitGrantSlackSharedChannelWebhook,
    ),
}
