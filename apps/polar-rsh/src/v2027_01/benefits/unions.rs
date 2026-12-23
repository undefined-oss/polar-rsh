//! Union types of the `benefits` resource.
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(tag = "type", deny_unknown_fields)]
pub enum BenefitCreate {
    #[serde(rename = "custom")]
    Custom {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitCustomMetadataKey,
                crate::v2027_01::benefits::unions::BenefitCustomCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitCustomDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitCustomCreateProperties,
    },
    #[serde(rename = "discord")]
    Discord {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitDiscordMetadataKey,
                crate::v2027_01::benefits::unions::BenefitDiscordCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitDiscordDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitDiscordCreateProperties,
    },
    #[serde(rename = "github_repository")]
    GithubRepository {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitGitHubRepositoryMetadataKey,
                crate::v2027_01::benefits::unions::BenefitGitHubRepositoryCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitGitHubRepositoryDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitGitHubRepositoryCreateProperties,
    },
    #[serde(rename = "downloadables")]
    Downloadables {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitDownloadablesMetadataKey,
                crate::v2027_01::benefits::unions::BenefitDownloadablesCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitDownloadablesDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitDownloadablesCreateProperties,
    },
    #[serde(rename = "license_keys")]
    LicenseKeys {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitLicenseKeysMetadataKey,
                crate::v2027_01::benefits::unions::BenefitLicenseKeysCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitLicenseKeysDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitLicenseKeysCreateProperties,
    },
    #[serde(rename = "meter_credit")]
    MeterCredit {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitMeterCreditMetadataKey,
                crate::v2027_01::benefits::unions::BenefitMeterCreditCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitMeterCreditDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitMeterCreditCreateProperties,
    },
    #[serde(rename = "feature_flag")]
    FeatureFlag {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitFeatureFlagMetadataKey,
                crate::v2027_01::benefits::unions::BenefitFeatureFlagCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitFeatureFlagDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitFeatureFlagCreateProperties,
    },
    #[serde(rename = "slack_shared_channel")]
    SlackSharedChannel {
        ///An ID from your own system to reference this resource. It must be unique within the organization for this type of resource. It must start with a letter or digit and contain only letters, digits, `_`, `-`, `.` and `:`.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        external_id: Option<String>,
        ///Key-value object allowing you to store additional information.
        ///
        ///The key must be a string with a maximum length of **40 characters**.
        ///The value must be either:
        ///
        ///* A string with a maximum length of **500 characters**
        ///* An integer
        ///* A floating-point number
        ///* A boolean
        ///
        ///You can store up to **50 key-value pairs**.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
        )]
        metadata: Option<
            std::collections::BTreeMap<
                crate::v2027_01::benefits::newtypes::BenefitSlackSharedChannelMetadataKey,
                crate::v2027_01::benefits::unions::BenefitSlackSharedChannelCreateMetadataAdditionalPropertiesUnion,
            >,
        >,
        ///The description of the benefit. Will be displayed on products having this benefit.
        description: crate::v2027_01::benefits::newtypes::BenefitSlackSharedChannelDescription,
        ///The ID of the organization owning the benefit. **Required unless you use an organization token.**
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        organization_id: presence_rs::Presence<
            crate::v2027_01::common::ids::OrganizationId,
        >,
        ///The visibility of the benefit in the customer portal.
        #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
        visibility: presence_rs::Presence<
            crate::v2027_01::common::enums::BenefitVisibility,
        >,
        properties: crate::v2027_01::benefits::types::BenefitSlackSharedChannelCreateProperties,
    },
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitCustomCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitCustomMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitCustomUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitCustomMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitDiscordCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitDiscordMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitDiscordUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitDiscordMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitDownloadablesCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitDownloadablesMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitDownloadablesUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitDownloadablesMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitFeatureFlagCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitFeatureFlagMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitFeatureFlagUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitFeatureFlagMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitGitHubRepositoryCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitGitHubRepositoryMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitGitHubRepositoryUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitGitHubRepositoryMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitLicenseKeysCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitLicenseKeysMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitLicenseKeysUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitLicenseKeysMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitMeterCreditCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitMeterCreditMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitMeterCreditUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitMeterCreditMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitSlackSharedChannelCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitSlackSharedChannelMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitSlackSharedChannelUpdateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::benefits::newtypes::BenefitSlackSharedChannelMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `benefits` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum BenefitsUpdateRequestUnion {
    BenefitCustomUpdate(crate::v2027_01::benefits::types::BenefitCustomUpdate),
    BenefitDiscordUpdate(crate::v2027_01::benefits::types::BenefitDiscordUpdate),
    BenefitGitHubRepositoryUpdate(crate::v2027_01::benefits::types::BenefitGitHubRepositoryUpdate),
    BenefitDownloadablesUpdate(crate::v2027_01::benefits::types::BenefitDownloadablesUpdate),
    BenefitLicenseKeysUpdate(crate::v2027_01::benefits::types::BenefitLicenseKeysUpdate),
    BenefitMeterCreditUpdate(crate::v2027_01::benefits::types::BenefitMeterCreditUpdate),
    BenefitFeatureFlagUpdate(crate::v2027_01::benefits::types::BenefitFeatureFlagUpdate),
    BenefitSlackSharedChannelUpdate(
        crate::v2027_01::benefits::types::BenefitSlackSharedChannelUpdate,
    ),
}
