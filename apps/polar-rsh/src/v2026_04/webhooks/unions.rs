//! Webhook event payloads.
/// A union type of the `webhooks` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitGrantWebhook {
    BenefitGrantDiscordWebhook(crate::v2026_04::webhooks::types::BenefitGrantDiscordWebhook),
    BenefitGrantCustomWebhook(crate::v2026_04::webhooks::types::BenefitGrantCustomWebhook),
    BenefitGrantGitHubRepositoryWebhook(
        crate::v2026_04::webhooks::types::BenefitGrantGitHubRepositoryWebhook,
    ),
    BenefitGrantDownloadablesWebhook(
        crate::v2026_04::webhooks::types::BenefitGrantDownloadablesWebhook,
    ),
    BenefitGrantLicenseKeysWebhook(
        crate::v2026_04::webhooks::types::BenefitGrantLicenseKeysWebhook,
    ),
    BenefitGrantMeterCreditWebhook(
        crate::v2026_04::webhooks::types::BenefitGrantMeterCreditWebhook,
    ),
    BenefitGrantFeatureFlagWebhook(
        crate::v2026_04::webhooks::types::BenefitGrantFeatureFlagWebhook,
    ),
    BenefitGrantSlackSharedChannelWebhook(
        crate::v2026_04::webhooks::types::BenefitGrantSlackSharedChannelWebhook,
    ),
}
