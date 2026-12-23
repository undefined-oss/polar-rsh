//! Union types of the `refunds` resource.
/// A union type of the `refunds` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum RefundCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2026_10::refunds::newtypes::RefundMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
