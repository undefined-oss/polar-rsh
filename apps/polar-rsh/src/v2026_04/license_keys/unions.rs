//! Union types of the `license_keys` resource.
/// A union type of the `license_keys` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LicenseKeyActivateConditionsAdditionalPropertiesUnion {
    String(crate::v2026_04::license_keys::newtypes::LicenseKeyActivateConditionsValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `license_keys` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LicenseKeyActivateMetaAdditionalPropertiesUnion {
    String(crate::v2026_04::license_keys::newtypes::LicenseKeyActivateMetaValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `license_keys` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LicenseKeyActivationBaseMetaAdditionalPropertiesUnion {
    String(String),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `license_keys` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LicenseKeyActivationCreatedMetaAdditionalPropertiesUnion {
    String(String),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `license_keys` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LicenseKeyActivationReadMetaAdditionalPropertiesUnion {
    String(String),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
/// A union type of the `license_keys` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum LicenseKeyValidateConditionsAdditionalPropertiesUnion {
    String(crate::v2026_04::license_keys::newtypes::LicenseKeyValidateConditionsValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
