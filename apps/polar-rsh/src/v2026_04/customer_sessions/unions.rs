//! Union types of the `customer_sessions` resource.
/// A union type of the `customer_sessions` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum CustomerSessionsCreateRequestUnion {
    CustomerSessionCustomerIdCreate(
        crate::v2026_04::customer_sessions::types::CustomerSessionCustomerIdCreate,
    ),
    CustomerSessionCustomerExternalIdCreate(
        crate::v2026_04::customer_sessions::types::CustomerSessionCustomerExternalIdCreate,
    ),
}
