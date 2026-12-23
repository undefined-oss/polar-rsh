//! Data types of the `organization_domains` resource.
/// Required fields accepted by
/// [`OrganizationDomain::new`](OrganizationDomain::new).
#[derive(Debug, Clone)]
pub struct OrganizationDomainRequired {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::DomainId,
    /// Domain name.
    pub domain: String,
    /// When Polar verified the domain. `null` while pending.
    pub verified_at: Option<jiff::Timestamp>,
    /// Name of the DNS TXT record that proves ownership.
    pub verification_record_name: String,
    /// Value of the DNS TXT record that proves ownership.
    pub verification_record_value: Option<String>,
}
/// A data type of the `organization_domains` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationDomain {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::DomainId,
    /// Domain name.
    pub domain: String,
    /// When Polar verified the domain. `null` while pending.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub verified_at: Option<jiff::Timestamp>,
    /// Name of the DNS TXT record that proves ownership.
    pub verification_record_name: String,
    /// Value of the DNS TXT record that proves ownership.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub verification_record_value: Option<String>,
}
#[allow(clippy::type_complexity)]
impl OrganizationDomain {
    pub fn new(required: OrganizationDomainRequired) -> Self {
        Self {
            created_at: required.created_at,
            modified_at: required.modified_at,
            id: required.id,
            domain: required.domain,
            verified_at: required.verified_at,
            verification_record_name: required.verification_record_name,
            verification_record_value: required.verification_record_value,
        }
    }
}
/// Required fields accepted by
/// [`OrganizationDomainAlreadyExists::new`](OrganizationDomainAlreadyExists::new).
#[derive(Debug, Clone)]
pub struct OrganizationDomainAlreadyExistsRequired {
    pub detail: String,
}
/// A data type of the `organization_domains` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct OrganizationDomainAlreadyExists {
    pub error: monostate::MustBe!("OrganizationDomainAlreadyExists"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl OrganizationDomainAlreadyExists {
    pub fn new(required: OrganizationDomainAlreadyExistsRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
/// Required fields accepted by
/// [`OrganizationDomainCreate::new`](OrganizationDomainCreate::new).
#[derive(Debug, Clone)]
pub struct OrganizationDomainCreateRequired {
    /// Domain name, without scheme or path.
    pub domain: String,
}
/// A data type of the `organization_domains` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationDomainCreate {
    /// Domain name, without scheme or path.
    pub domain: String,
}
#[allow(clippy::type_complexity)]
impl OrganizationDomainCreate {
    pub fn new(required: OrganizationDomainCreateRequired) -> Self {
        Self { domain: required.domain }
    }
}
/// Required fields accepted by
/// [`OrganizationDomainRequiredBySso::new`](OrganizationDomainRequiredBySso::new).
#[derive(Debug, Clone)]
pub struct OrganizationDomainRequiredBySsoRequired {
    pub detail: String,
}
/// A data type of the `organization_domains` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct OrganizationDomainRequiredBySso {
    pub error: monostate::MustBe!("OrganizationDomainRequiredBySSO"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl OrganizationDomainRequiredBySso {
    pub fn new(required: OrganizationDomainRequiredBySsoRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
/// Required fields accepted by
/// [`OrganizationDomainVerificationFailed::new`](OrganizationDomainVerificationFailed::new).
#[derive(Debug, Clone)]
pub struct OrganizationDomainVerificationFailedRequired {
    pub detail: String,
}
/// A data type of the `organization_domains` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct OrganizationDomainVerificationFailed {
    pub error: monostate::MustBe!("OrganizationDomainVerificationFailed"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl OrganizationDomainVerificationFailed {
    pub fn new(required: OrganizationDomainVerificationFailedRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
/// Required fields accepted by
/// [`OrganizationDomainVerifiedElsewhere::new`](OrganizationDomainVerifiedElsewhere::new).
#[derive(Debug, Clone)]
pub struct OrganizationDomainVerifiedElsewhereRequired {
    pub detail: String,
}
/// A data type of the `organization_domains` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct OrganizationDomainVerifiedElsewhere {
    pub error: monostate::MustBe!("OrganizationDomainVerifiedElsewhere"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl OrganizationDomainVerifiedElsewhere {
    pub fn new(required: OrganizationDomainVerifiedElsewhereRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
