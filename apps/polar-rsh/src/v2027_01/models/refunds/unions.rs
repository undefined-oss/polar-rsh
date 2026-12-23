#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum RefundCreateMetadataAdditionalPropertiesUnion {
    String(crate::v2027_01::models::refunds::newtypes::RefundMetadataValueString),
    Integer(i64),
    Number(f64),
    Boolean(bool),
}
