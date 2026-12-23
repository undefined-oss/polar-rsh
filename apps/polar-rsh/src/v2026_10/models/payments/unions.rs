#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
pub enum Payment {
    CardPayment(crate::v2026_10::models::payments::types::CardPayment),
    KrCardPayment(crate::v2026_10::models::payments::types::KrCardPayment),
    GenericPayment(crate::v2026_10::models::payments::types::GenericPayment),
}
