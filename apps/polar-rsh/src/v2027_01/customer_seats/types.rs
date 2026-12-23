//! Data types of the `customer_seats` resource.
/// Required fields accepted by
/// [`CustomerSeatClaimResponse::new`](CustomerSeatClaimResponse::new).
#[derive(Debug, Clone)]
pub struct CustomerSeatClaimResponseRequired {
    /// The claimed seat
    pub seat: crate::v2027_01::common::types::CustomerSeat,
    /// Session token for immediate customer portal access
    pub customer_session_token: String,
}
/// Response after successfully claiming a seat.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct CustomerSeatClaimResponse {
    /// The claimed seat
    pub seat: crate::v2027_01::common::types::CustomerSeat,
    /// Session token for immediate customer portal access
    pub customer_session_token: String,
}
#[allow(clippy::type_complexity)]
impl CustomerSeatClaimResponse {
    pub fn new(required: CustomerSeatClaimResponseRequired) -> Self {
        Self { seat: required.seat, customer_session_token: required.customer_session_token }
    }
}
/// A data type of the `customer_seats` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct SeatAssign {
    /// Subscription ID. Required if neither order_id nor checkout_id is
    /// provided.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub subscription_id: presence_rs::Presence<crate::v2027_01::common::ids::SubscriptionId>,
    /// Order ID for one-time purchases. Required if subscription_id is not
    /// provided.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub order_id: presence_rs::Presence<crate::v2027_01::common::ids::OrderId>,
    /// Email of the customer to assign the seat to
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub email: presence_rs::Presence<String>,
    /// External customer ID for the seat assignment
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub external_customer_id: presence_rs::Presence<String>,
    /// Customer ID for the seat assignment
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub customer_id: presence_rs::Presence<crate::v2027_01::common::ids::CustomerId>,
    /// External member ID for the seat assignment. Can be used alone (lookup
    /// existing member) or with email (create/validate member).
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub external_member_id: presence_rs::Presence<String>,
    /// Member ID for the seat assignment.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub member_id: presence_rs::Presence<crate::v2027_01::common::ids::MemberId>,
    /// Additional metadata for the seat (max 10 keys, 1KB total)
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub metadata: presence_rs::Presence<std::collections::BTreeMap<String, serde_json::Value>>,
    /// If true, the seat will be immediately claimed without sending an
    /// invitation email. API-only feature.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub immediate_claim: Option<bool>,
}
#[allow(clippy::type_complexity)]
impl SeatAssign {
    pub fn new() -> Self {
        Self::default()
    }

    /// Subscription ID. Required if neither order_id nor checkout_id is
    /// provided.
    #[allow(clippy::should_implement_trait)]
    pub fn subscription_id(mut self, value: crate::v2027_01::common::ids::SubscriptionId) -> Self {
        self.subscription_id = presence_rs::Presence::Some(value);
        self
    }

    /// Order ID for one-time purchases. Required if subscription_id is not
    /// provided.
    #[allow(clippy::should_implement_trait)]
    pub fn order_id(mut self, value: crate::v2027_01::common::ids::OrderId) -> Self {
        self.order_id = presence_rs::Presence::Some(value);
        self
    }

    /// Email of the customer to assign the seat to
    #[allow(clippy::should_implement_trait)]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = presence_rs::Presence::Some(value.into());
        self
    }

    /// External customer ID for the seat assignment
    #[allow(clippy::should_implement_trait)]
    pub fn external_customer_id(mut self, value: impl Into<String>) -> Self {
        self.external_customer_id = presence_rs::Presence::Some(value.into());
        self
    }

    /// Customer ID for the seat assignment
    #[allow(clippy::should_implement_trait)]
    pub fn customer_id(mut self, value: crate::v2027_01::common::ids::CustomerId) -> Self {
        self.customer_id = presence_rs::Presence::Some(value);
        self
    }

    /// External member ID for the seat assignment. Can be used alone (lookup
    /// existing member) or with email (create/validate member).
    #[allow(clippy::should_implement_trait)]
    pub fn external_member_id(mut self, value: impl Into<String>) -> Self {
        self.external_member_id = presence_rs::Presence::Some(value.into());
        self
    }

    /// Member ID for the seat assignment.
    #[allow(clippy::should_implement_trait)]
    pub fn member_id(mut self, value: crate::v2027_01::common::ids::MemberId) -> Self {
        self.member_id = presence_rs::Presence::Some(value);
        self
    }

    /// Additional metadata for the seat (max 10 keys, 1KB total)
    #[allow(clippy::should_implement_trait)]
    pub fn metadata(
        mut self,
        value: std::collections::BTreeMap<String, serde_json::Value>,
    ) -> Self {
        self.metadata = presence_rs::Presence::Some(value);
        self
    }

    /// If true, the seat will be immediately claimed without sending an
    /// invitation email. API-only feature.
    #[allow(clippy::should_implement_trait)]
    pub fn immediate_claim(mut self, value: bool) -> Self {
        self.immediate_claim = Some(value);
        self
    }
}
/// Required fields accepted by [`SeatClaim::new`](SeatClaim::new).
#[derive(Debug, Clone)]
pub struct SeatClaimRequired {
    /// Invitation token to claim the seat
    pub invitation_token: String,
}
/// A data type of the `customer_seats` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct SeatClaim {
    /// Invitation token to claim the seat
    pub invitation_token: String,
}
#[allow(clippy::type_complexity)]
impl SeatClaim {
    pub fn new(required: SeatClaimRequired) -> Self {
        Self { invitation_token: required.invitation_token }
    }
}
/// Required fields accepted by [`SeatClaimInfo::new`](SeatClaimInfo::new).
#[derive(Debug, Clone)]
pub struct SeatClaimInfoRequired {
    /// Name of the product
    pub product_name: String,
    /// ID of the product
    pub product_id: crate::v2027_01::common::ids::ProductId,
    /// Name of the organization
    pub organization_name: Option<String>,
    /// Slug of the organization
    pub organization_slug: Option<String>,
    /// Email of the customer assigned to this seat
    pub customer_email: String,
    /// Whether the seat can be claimed
    pub can_claim: bool,
}
/// Read-only information about a seat claim invitation.
/// Safe for email scanners - no side effects when fetched.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct SeatClaimInfo {
    /// Name of the product
    pub product_name: String,
    /// ID of the product
    pub product_id: crate::v2027_01::common::ids::ProductId,
    /// Name of the organization
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub organization_name: Option<String>,
    /// Slug of the organization
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub organization_slug: Option<String>,
    /// Email of the customer assigned to this seat
    pub customer_email: String,
    /// Whether the seat can be claimed
    pub can_claim: bool,
}
#[allow(clippy::type_complexity)]
impl SeatClaimInfo {
    pub fn new(required: SeatClaimInfoRequired) -> Self {
        Self {
            product_name: required.product_name,
            product_id: required.product_id,
            organization_name: required.organization_name,
            organization_slug: required.organization_slug,
            customer_email: required.customer_email,
            can_claim: required.can_claim,
        }
    }
}
