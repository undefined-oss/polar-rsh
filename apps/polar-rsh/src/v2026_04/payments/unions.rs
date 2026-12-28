//! Union types of the `payments` resource.
/// A union type of the `payments` resource.
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Payment {
    CardPayment(crate::v2026_04::payments::types::CardPayment),
    KrCardPayment(crate::v2026_04::payments::types::KrCardPayment),
    GenericPayment(crate::v2026_04::payments::types::GenericPayment),
}
