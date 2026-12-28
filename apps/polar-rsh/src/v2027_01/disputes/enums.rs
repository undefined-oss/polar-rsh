//! Enumerations of the `disputes` resource.
use serde::{Deserialize, Serialize};
/// An enumeration of the `disputes` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum DisputeEvidenceField {
    #[serde(rename = "access_activity_log")]
    AccessActivityLog,
    #[serde(rename = "cancellation_policy")]
    CancellationPolicy,
    #[serde(rename = "cancellation_policy_disclosure")]
    CancellationPolicyDisclosure,
    #[serde(rename = "cancellation_rebuttal")]
    CancellationRebuttal,
    #[serde(rename = "customer_communication")]
    CustomerCommunication,
    #[serde(rename = "customer_email_address")]
    CustomerEmailAddress,
    #[serde(rename = "customer_name")]
    CustomerName,
    #[serde(rename = "customer_purchase_ip")]
    CustomerPurchaseIp,
    #[serde(rename = "duplicate_charge_documentation")]
    DuplicateChargeDocumentation,
    #[serde(rename = "duplicate_charge_explanation")]
    DuplicateChargeExplanation,
    #[serde(rename = "product_description")]
    ProductDescription,
    #[serde(rename = "refund_policy")]
    RefundPolicy,
    #[serde(rename = "refund_policy_disclosure")]
    RefundPolicyDisclosure,
    #[serde(rename = "refund_refusal_explanation")]
    RefundRefusalExplanation,
    #[serde(rename = "uncategorized_file")]
    UncategorizedFile,
    #[serde(rename = "uncategorized_text")]
    UncategorizedText,
}
impl DisputeEvidenceField {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AccessActivityLog => "access_activity_log",
            Self::CancellationPolicy => "cancellation_policy",
            Self::CancellationPolicyDisclosure => "cancellation_policy_disclosure",
            Self::CancellationRebuttal => "cancellation_rebuttal",
            Self::CustomerCommunication => "customer_communication",
            Self::CustomerEmailAddress => "customer_email_address",
            Self::CustomerName => "customer_name",
            Self::CustomerPurchaseIp => "customer_purchase_ip",
            Self::DuplicateChargeDocumentation => "duplicate_charge_documentation",
            Self::DuplicateChargeExplanation => "duplicate_charge_explanation",
            Self::ProductDescription => "product_description",
            Self::RefundPolicy => "refund_policy",
            Self::RefundPolicyDisclosure => "refund_policy_disclosure",
            Self::RefundRefusalExplanation => "refund_refusal_explanation",
            Self::UncategorizedFile => "uncategorized_file",
            Self::UncategorizedText => "uncategorized_text",
        }
    }
}
impl ::std::fmt::Display for DisputeEvidenceField {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for DisputeEvidenceField {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `disputes` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum DisputeEvidenceKind {
    #[serde(rename = "text")]
    Text,
    #[serde(rename = "file")]
    File,
}
impl DisputeEvidenceKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::File => "file",
        }
    }
}
impl ::std::fmt::Display for DisputeEvidenceKind {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for DisputeEvidenceKind {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `disputes` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum DisputeEvidenceSource {
    #[serde(rename = "merchant")]
    Merchant,
    #[serde(rename = "platform")]
    Platform,
}
impl DisputeEvidenceSource {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Merchant => "merchant",
            Self::Platform => "platform",
        }
    }
}
impl ::std::fmt::Display for DisputeEvidenceSource {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for DisputeEvidenceSource {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
/// An enumeration of the `disputes` resource.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize)]
pub enum DisputeSortProperty {
    #[serde(rename = "created_at")]
    CreatedAt,
    #[serde(rename = "amount")]
    Amount,
}
impl DisputeSortProperty {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::CreatedAt => "created_at",
            Self::Amount => "amount",
        }
    }
}
impl ::std::fmt::Display for DisputeSortProperty {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        f.write_str(self.as_str())
    }
}
impl AsRef<str> for DisputeSortProperty {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
