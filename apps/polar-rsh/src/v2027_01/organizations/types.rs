//! Data types of the `organizations` resource.
/// Required fields accepted by
/// [`AmbiguousExternalOrganizationId::new`](AmbiguousExternalOrganizationId::new).
#[derive(Debug, Clone)]
pub struct AmbiguousExternalOrganizationIdRequired {
    pub detail: String,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct AmbiguousExternalOrganizationId {
    pub error: monostate::MustBe!("AmbiguousExternalOrganizationID"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl AmbiguousExternalOrganizationId {
    pub fn new(required: AmbiguousExternalOrganizationIdRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
/// Required fields accepted by
/// [`CannotCreateOrganizationError::new`](CannotCreateOrganizationError::new).
#[derive(Debug, Clone)]
pub struct CannotCreateOrganizationErrorRequired {
    pub detail: String,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct CannotCreateOrganizationError {
    pub error: monostate::MustBe!("CannotCreateOrganizationError"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl CannotCreateOrganizationError {
    pub fn new(required: CannotCreateOrganizationErrorRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
/// Required fields accepted by
/// [`CustomerOrganizationData::new`](CustomerOrganizationData::new).
#[derive(Debug, Clone)]
pub struct CustomerOrganizationDataRequired {
    pub organization: crate::v2027_01::common::types::CustomerOrganization,
    pub products: Vec<crate::v2027_01::organizations::types::CustomerProduct>,
}
/// Schema of an organization and related data for customer portal.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct CustomerOrganizationData {
    pub organization: crate::v2027_01::common::types::CustomerOrganization,
    pub products: Vec<crate::v2027_01::organizations::types::CustomerProduct>,
}
#[allow(clippy::type_complexity)]
impl CustomerOrganizationData {
    pub fn new(required: CustomerOrganizationDataRequired) -> Self {
        Self { organization: required.organization, products: required.products }
    }
}
/// Required fields accepted by [`CustomerProduct::new`](CustomerProduct::new).
#[derive(Debug, Clone)]
pub struct CustomerProductRequired {
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::ProductId,
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    pub modified_at: Option<jiff::Timestamp>,
    /// The interval unit for the trial period.
    pub trial_interval: Option<crate::v2027_01::common::enums::TrialInterval>,
    /// The number of interval units for the trial period.
    pub trial_interval_count: Option<i64>,
    /// The name of the product.
    pub name: String,
    /// The description of the product.
    pub description: Option<String>,
    /// The visibility of the product.
    pub visibility: crate::v2027_01::common::enums::ProductVisibility,
    /// The recurring interval of the product. If `None`, the product is a
    /// one-time purchase.
    pub recurring_interval: Option<crate::v2027_01::common::enums::RecurringInterval>,
    /// Number of interval units of the subscription. If this is set to 1 the
    /// charge will happen every interval (e.g. every month), if set to 2 it
    /// will be every other month, and so on. None for one-time products.
    pub recurring_interval_count: Option<i64>,
    /// The meter cycle of the product, independent of the billing interval. If
    /// `None`, metered concerns follow the billing interval.
    pub meter_interval: Option<crate::v2027_01::common::enums::RecurringInterval>,
    /// Number of meter interval units. None when no meter cycle is set.
    pub meter_interval_count: Option<i64>,
    /// Whether the product is a subscription.
    pub is_recurring: bool,
    /// Whether the product is archived and no longer available.
    pub is_archived: bool,
    /// The ID of the organization owning the product.
    pub organization_id: crate::v2027_01::common::ids::OrganizationId,
    /// An ID from your own system to reference this resource. It must be unique
    /// within the organization for this type of resource.
    pub external_id: Option<String>,
    /// List of available prices for this product.
    pub prices: Vec<crate::v2027_01::common::unions::ProductPrice>,
    /// List of benefits granted by the product.
    pub benefits: Vec<crate::v2027_01::common::unions::BenefitPublic>,
    /// The medias associated to the product.
    pub medias: Vec<crate::v2027_01::common::types::ProductMediaFileRead>,
}
/// Schema of a product for customer portal.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct CustomerProduct {
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::ProductId,
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub modified_at: Option<jiff::Timestamp>,
    /// The interval unit for the trial period.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub trial_interval: Option<crate::v2027_01::common::enums::TrialInterval>,
    /// The number of interval units for the trial period.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub trial_interval_count: Option<i64>,
    /// The name of the product.
    pub name: String,
    /// The description of the product.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub description: Option<String>,
    /// The visibility of the product.
    pub visibility: crate::v2027_01::common::enums::ProductVisibility,
    /// The recurring interval of the product. If `None`, the product is a
    /// one-time purchase.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub recurring_interval: Option<crate::v2027_01::common::enums::RecurringInterval>,
    /// Number of interval units of the subscription. If this is set to 1 the
    /// charge will happen every interval (e.g. every month), if set to 2 it
    /// will be every other month, and so on. None for one-time products.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub recurring_interval_count: Option<i64>,
    /// The meter cycle of the product, independent of the billing interval. If
    /// `None`, metered concerns follow the billing interval.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub meter_interval: Option<crate::v2027_01::common::enums::RecurringInterval>,
    /// Number of meter interval units. None when no meter cycle is set.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub meter_interval_count: Option<i64>,
    /// Whether the product is a subscription.
    pub is_recurring: bool,
    /// Whether the product is archived and no longer available.
    pub is_archived: bool,
    /// The ID of the organization owning the product.
    pub organization_id: crate::v2027_01::common::ids::OrganizationId,
    /// An ID from your own system to reference this resource. It must be unique
    /// within the organization for this type of resource.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub external_id: Option<String>,
    /// List of available prices for this product.
    pub prices: Vec<crate::v2027_01::common::unions::ProductPrice>,
    /// List of benefits granted by the product.
    pub benefits: Vec<crate::v2027_01::common::unions::BenefitPublic>,
    /// The medias associated to the product.
    pub medias: Vec<crate::v2027_01::common::types::ProductMediaFileRead>,
}
#[allow(clippy::type_complexity)]
impl CustomerProduct {
    pub fn new(required: CustomerProductRequired) -> Self {
        Self {
            id: required.id,
            created_at: required.created_at,
            modified_at: required.modified_at,
            trial_interval: required.trial_interval,
            trial_interval_count: required.trial_interval_count,
            name: required.name,
            description: required.description,
            visibility: required.visibility,
            recurring_interval: required.recurring_interval,
            recurring_interval_count: required.recurring_interval_count,
            meter_interval: required.meter_interval,
            meter_interval_count: required.meter_interval_count,
            is_recurring: required.is_recurring,
            is_archived: required.is_archived,
            organization_id: required.organization_id,
            external_id: required.external_id,
            prices: required.prices,
            benefits: required.benefits,
            medias: required.medias,
        }
    }
}
/// Required fields accepted by
/// [`DisputeAutoAcceptNotEnabled::new`](DisputeAutoAcceptNotEnabled::new).
#[derive(Debug, Clone)]
pub struct DisputeAutoAcceptNotEnabledRequired {
    pub detail: String,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct DisputeAutoAcceptNotEnabled {
    pub error: monostate::MustBe!("DisputeAutoAcceptNotEnabled"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl DisputeAutoAcceptNotEnabled {
    pub fn new(required: DisputeAutoAcceptNotEnabledRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
/// Required fields accepted by [`Organization::new`](Organization::new).
#[derive(Debug, Clone)]
pub struct OrganizationRequired {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::OrganizationId,
    /// Organization name for display, falling back to the slug and then the ID.
    pub display_name: String,
    /// Organization name shown in checkout, customer portal, emails etc.
    pub name: Option<String>,
    /// Organization slug used in checkout, the customer portal and card
    /// statements.
    pub slug: Option<String>,
    /// Avatar URL shown in checkout, customer portal, emails etc.
    pub avatar_url: Option<String>,
    /// Proration behavior applied when customer updates their subscription from
    /// the portal.
    pub proration_behavior:
        crate::v2027_01::organizations::unions::OrganizationProrationBehaviorUnion,
    /// Whether customers can update their subscriptions from the customer
    /// portal.
    pub allow_customer_updates: bool,
    /// Public support email.
    pub email: Option<String>,
    /// Official website of the organization.
    pub website: Option<String>,
    /// Current organization status
    pub status: crate::v2027_01::organizations::enums::OrganizationStatus,
    /// When the business details were submitted for review.
    pub details_submitted_at: Option<jiff::Timestamp>,
    /// When Polar requested that the organization review and resubmit its
    /// onboarding information, if applicable.
    pub onboarding_resubmission_requested_at: Option<jiff::Timestamp>,
    /// Whether members must access this organization through its SSO
    /// connection.
    pub sso_enforced: bool,
    /// Default presentment currency. Used as fallback in checkout and customer
    /// portal, if the customer's local currency is not available.
    pub default_presentment_currency: String,
    /// Default tax behavior applied on products.
    pub default_tax_behavior: crate::v2027_01::common::enums::TaxBehaviorOption,
    /// Organization feature settings
    pub feature_settings:
        Option<crate::v2027_01::organizations::types::OrganizationFeatureSettings>,
    /// Settings related to subscriptions management
    pub subscription_settings:
        crate::v2027_01::organizations::types::OrganizationSubscriptionSettingsOutput,
    /// Settings related to customer emails
    pub customer_email_settings:
        crate::v2027_01::organizations::types::OrganizationCustomerEmailSettings,
    /// Settings related to the customer portal
    pub customer_portal_settings:
        crate::v2027_01::common::types::OrganizationCustomerPortalSettings,
    /// Settings related to disputes
    pub dispute_settings: crate::v2027_01::organizations::types::OrganizationDisputeSettings,
    /// ID of the platform that manages the organization.
    pub platform_id: Option<crate::v2027_01::common::ids::PlatformId>,
    /// ID of the organization in its platform's system.
    pub external_id: Option<String>,
    /// ID of the transactions account.
    pub account_id: Option<crate::v2027_01::common::ids::AccountId>,
    /// ID of the payout account.
    pub payout_account_id: Option<crate::v2027_01::common::ids::PayoutAccountId>,
    /// Capabilities currently granted to the organization.
    pub capabilities: crate::v2027_01::organizations::types::OrganizationCapabilities,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct Organization {
    /// Creation timestamp of the object.
    pub created_at: jiff::Timestamp,
    /// Last modification timestamp of the object.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub modified_at: Option<jiff::Timestamp>,
    /// The ID of the object.
    pub id: crate::v2027_01::common::ids::OrganizationId,
    /// Organization name for display, falling back to the slug and then the ID.
    pub display_name: String,
    /// Organization name shown in checkout, customer portal, emails etc.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub name: Option<String>,
    /// Organization slug used in checkout, the customer portal and card
    /// statements.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub slug: Option<String>,
    /// Avatar URL shown in checkout, customer portal, emails etc.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub avatar_url: Option<String>,
    /// Proration behavior applied when customer updates their subscription from
    /// the portal.
    pub proration_behavior:
        crate::v2027_01::organizations::unions::OrganizationProrationBehaviorUnion,
    /// Whether customers can update their subscriptions from the customer
    /// portal.
    pub allow_customer_updates: bool,
    /// Public support email.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub email: Option<String>,
    /// Official website of the organization.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub website: Option<String>,
    /// Current organization status
    pub status: crate::v2027_01::organizations::enums::OrganizationStatus,
    /// When the business details were submitted for review.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub details_submitted_at: Option<jiff::Timestamp>,
    /// When Polar requested that the organization review and resubmit its
    /// onboarding information, if applicable.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub onboarding_resubmission_requested_at: Option<jiff::Timestamp>,
    /// Whether members must access this organization through its SSO
    /// connection.
    pub sso_enforced: bool,
    /// Default presentment currency. Used as fallback in checkout and customer
    /// portal, if the customer's local currency is not available.
    pub default_presentment_currency: String,
    /// Default tax behavior applied on products.
    pub default_tax_behavior: crate::v2027_01::common::enums::TaxBehaviorOption,
    /// Organization feature settings
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub feature_settings:
        Option<crate::v2027_01::organizations::types::OrganizationFeatureSettings>,
    /// Settings related to subscriptions management
    pub subscription_settings:
        crate::v2027_01::organizations::types::OrganizationSubscriptionSettingsOutput,
    /// Settings related to customer emails
    pub customer_email_settings:
        crate::v2027_01::organizations::types::OrganizationCustomerEmailSettings,
    /// Settings related to the customer portal
    pub customer_portal_settings:
        crate::v2027_01::common::types::OrganizationCustomerPortalSettings,
    /// Settings related to disputes
    pub dispute_settings: crate::v2027_01::organizations::types::OrganizationDisputeSettings,
    /// Two-letter country code (ISO 3166-1 alpha-2).
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub country: presence_rs::Presence<crate::v2027_01::common::enums::CountryAlpha2>,
    /// ID of the platform that manages the organization.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub platform_id: Option<crate::v2027_01::common::ids::PlatformId>,
    /// ID of the organization in its platform's system.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub external_id: Option<String>,
    /// ID of the transactions account.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub account_id: Option<crate::v2027_01::common::ids::AccountId>,
    /// ID of the payout account.
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub payout_account_id: Option<crate::v2027_01::common::ids::PayoutAccountId>,
    /// Capabilities currently granted to the organization.
    pub capabilities: crate::v2027_01::organizations::types::OrganizationCapabilities,
}
#[allow(clippy::type_complexity)]
impl Organization {
    pub fn new(required: OrganizationRequired) -> Self {
        Self {
            created_at: required.created_at,
            modified_at: required.modified_at,
            id: required.id,
            display_name: required.display_name,
            name: required.name,
            slug: required.slug,
            avatar_url: required.avatar_url,
            proration_behavior: required.proration_behavior,
            allow_customer_updates: required.allow_customer_updates,
            email: required.email,
            website: required.website,
            status: required.status,
            details_submitted_at: required.details_submitted_at,
            onboarding_resubmission_requested_at: required.onboarding_resubmission_requested_at,
            sso_enforced: required.sso_enforced,
            default_presentment_currency: required.default_presentment_currency,
            default_tax_behavior: required.default_tax_behavior,
            feature_settings: required.feature_settings,
            subscription_settings: required.subscription_settings,
            customer_email_settings: required.customer_email_settings,
            customer_portal_settings: required.customer_portal_settings,
            dispute_settings: required.dispute_settings,
            country: presence_rs::Presence::Absent,
            platform_id: required.platform_id,
            external_id: required.external_id,
            account_id: required.account_id,
            payout_account_id: required.payout_account_id,
            capabilities: required.capabilities,
        }
    }

    /// Two-letter country code (ISO 3166-1 alpha-2).
    #[allow(clippy::should_implement_trait)]
    pub fn country(mut self, value: crate::v2027_01::common::enums::CountryAlpha2) -> Self {
        self.country = presence_rs::Presence::Some(value);
        self
    }
}
/// Required fields accepted by
/// [`OrganizationCapabilities::new`](OrganizationCapabilities::new).
#[derive(Debug, Clone)]
pub struct OrganizationCapabilitiesRequired {
    /// Whether the organization can accept new checkout payments.
    pub checkout_payments: bool,
    /// Whether the organization can process subscription renewals.
    pub subscription_renewals: bool,
    /// Whether the organization can withdraw its balance.
    pub payouts: bool,
    /// Whether the organization can issue refunds.
    pub refunds: bool,
    /// Whether the organization can access the API.
    pub api_access: bool,
    /// Whether the organization can access the dashboard.
    pub dashboard_access: bool,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationCapabilities {
    /// Whether the organization can accept new checkout payments.
    pub checkout_payments: bool,
    /// Whether the organization can process subscription renewals.
    pub subscription_renewals: bool,
    /// Whether the organization can withdraw its balance.
    pub payouts: bool,
    /// Whether the organization can issue refunds.
    pub refunds: bool,
    /// Whether the organization can access the API.
    pub api_access: bool,
    /// Whether the organization can access the dashboard.
    pub dashboard_access: bool,
}
#[allow(clippy::type_complexity)]
impl OrganizationCapabilities {
    pub fn new(required: OrganizationCapabilitiesRequired) -> Self {
        Self {
            checkout_payments: required.checkout_payments,
            subscription_renewals: required.subscription_renewals,
            payouts: required.payouts,
            refunds: required.refunds,
            api_access: required.api_access,
            dashboard_access: required.dashboard_access,
        }
    }
}
/// Required fields accepted by
/// [`OrganizationCompanyLegalEntitySchema::new`](OrganizationCompanyLegalEntitySchema::new).
#[derive(Debug, Clone)]
pub struct OrganizationCompanyLegalEntitySchemaRequired {
    pub registered_name: String,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationCompanyLegalEntitySchema {
    pub r#type: monostate::MustBe!("company"),
    pub registered_name: String,
}
#[allow(clippy::type_complexity)]
impl OrganizationCompanyLegalEntitySchema {
    pub fn new(required: OrganizationCompanyLegalEntitySchemaRequired) -> Self {
        Self { r#type: Default::default(), registered_name: required.registered_name }
    }
}
/// Required fields accepted by
/// [`OrganizationCreate::new`](OrganizationCreate::new).
#[derive(Debug, Clone)]
pub struct OrganizationCreateRequired {
    pub name: crate::v2027_01::organizations::newtypes::OrganizationName,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationCreate {
    pub name: crate::v2027_01::organizations::newtypes::OrganizationName,
    /// Required, except for an organization created by a platform.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub slug: presence_rs::Presence<crate::v2027_01::organizations::newtypes::OrganizationSlug>,
    /// ID of the organization in the platform's system. Only a platform can set
    /// it.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub external_id:
        presence_rs::Presence<crate::v2027_01::organizations::newtypes::OrganizationExternalId>,
    /// Prefix of customer invoice numbers. Defaults to the slug, or to the
    /// start of the organization ID. Only a platform can set it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub customer_invoice_prefix:
        Option<crate::v2027_01::organizations::newtypes::OrganizationCustomerInvoicePrefix>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub avatar_url:
        presence_rs::Presence<crate::v2027_01::organizations::newtypes::OrganizationAvatarUrl>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub legal_entity: presence_rs::Presence<
        crate::v2027_01::organizations::unions::OrganizationCreateLegalEntityAnyOf0Union,
    >,
    /// Public support email.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub email: presence_rs::Presence<String>,
    /// Official website of the organization.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub website:
        presence_rs::Presence<crate::v2027_01::organizations::newtypes::OrganizationWebsite>,
    /// Additional, private, business details Polar needs about active
    /// organizations for compliance (KYC).
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub details:
        presence_rs::Presence<crate::v2027_01::organizations::types::OrganizationDetailsInput>,
    /// Two-letter country code (ISO 3166-1 alpha-2).
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub country: presence_rs::Presence<crate::v2027_01::common::enums::CountryAlpha2Input>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub feature_settings: presence_rs::Presence<
        crate::v2027_01::organizations::types::OrganizationFeatureSettingsUpdate,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub subscription_settings: presence_rs::Presence<
        crate::v2027_01::organizations::types::OrganizationSubscriptionSettingsInput,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub customer_email_settings: presence_rs::Presence<
        crate::v2027_01::organizations::types::OrganizationCustomerEmailSettings,
    >,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub customer_portal_settings:
        presence_rs::Presence<crate::v2027_01::common::types::OrganizationCustomerPortalSettings>,
    /// Default presentment currency for the organization
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub default_presentment_currency: Option<crate::v2027_01::common::enums::PresentmentCurrency>,
    /// Default tax behavior applied on products.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub default_tax_behavior: Option<crate::v2027_01::common::enums::TaxBehaviorOption>,
}
#[allow(clippy::type_complexity)]
impl OrganizationCreate {
    pub fn new(required: OrganizationCreateRequired) -> Self {
        Self {
            name: required.name,
            slug: presence_rs::Presence::Absent,
            external_id: presence_rs::Presence::Absent,
            customer_invoice_prefix: None,
            avatar_url: presence_rs::Presence::Absent,
            legal_entity: presence_rs::Presence::Absent,
            email: presence_rs::Presence::Absent,
            website: presence_rs::Presence::Absent,
            details: presence_rs::Presence::Absent,
            country: presence_rs::Presence::Absent,
            feature_settings: presence_rs::Presence::Absent,
            subscription_settings: presence_rs::Presence::Absent,
            customer_email_settings: presence_rs::Presence::Absent,
            customer_portal_settings: presence_rs::Presence::Absent,
            default_presentment_currency: None,
            default_tax_behavior: None,
        }
    }

    /// Required, except for an organization created by a platform.
    #[allow(clippy::should_implement_trait)]
    pub fn slug(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationSlug,
    ) -> Self {
        self.slug = presence_rs::Presence::Some(value);
        self
    }

    /// ID of the organization in the platform's system. Only a platform can set
    /// it.
    #[allow(clippy::should_implement_trait)]
    pub fn external_id(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationExternalId,
    ) -> Self {
        self.external_id = presence_rs::Presence::Some(value);
        self
    }

    /// Prefix of customer invoice numbers. Defaults to the slug, or to the
    /// start of the organization ID. Only a platform can set it.
    #[allow(clippy::should_implement_trait)]
    pub fn customer_invoice_prefix(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationCustomerInvoicePrefix,
    ) -> Self {
        self.customer_invoice_prefix = Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn avatar_url(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationAvatarUrl,
    ) -> Self {
        self.avatar_url = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn legal_entity(
        mut self,
        value: crate::v2027_01::organizations::unions::OrganizationCreateLegalEntityAnyOf0Union,
    ) -> Self {
        self.legal_entity = presence_rs::Presence::Some(value);
        self
    }

    /// Public support email.
    #[allow(clippy::should_implement_trait)]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = presence_rs::Presence::Some(value.into());
        self
    }

    /// Official website of the organization.
    #[allow(clippy::should_implement_trait)]
    pub fn website(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationWebsite,
    ) -> Self {
        self.website = presence_rs::Presence::Some(value);
        self
    }

    /// Additional, private, business details Polar needs about active
    /// organizations for compliance (KYC).
    #[allow(clippy::should_implement_trait)]
    pub fn details(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationDetailsInput,
    ) -> Self {
        self.details = presence_rs::Presence::Some(value);
        self
    }

    /// Two-letter country code (ISO 3166-1 alpha-2).
    #[allow(clippy::should_implement_trait)]
    pub fn country(mut self, value: crate::v2027_01::common::enums::CountryAlpha2Input) -> Self {
        self.country = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn feature_settings(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationFeatureSettingsUpdate,
    ) -> Self {
        self.feature_settings = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn subscription_settings(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationSubscriptionSettingsInput,
    ) -> Self {
        self.subscription_settings = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn customer_email_settings(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationCustomerEmailSettings,
    ) -> Self {
        self.customer_email_settings = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn customer_portal_settings(
        mut self,
        value: crate::v2027_01::common::types::OrganizationCustomerPortalSettings,
    ) -> Self {
        self.customer_portal_settings = presence_rs::Presence::Some(value);
        self
    }

    /// Default presentment currency for the organization
    #[allow(clippy::should_implement_trait)]
    pub fn default_presentment_currency(
        mut self,
        value: crate::v2027_01::common::enums::PresentmentCurrency,
    ) -> Self {
        self.default_presentment_currency = Some(value);
        self
    }

    /// Default tax behavior applied on products.
    #[allow(clippy::should_implement_trait)]
    pub fn default_tax_behavior(
        mut self,
        value: crate::v2027_01::common::enums::TaxBehaviorOption,
    ) -> Self {
        self.default_tax_behavior = Some(value);
        self
    }
}
/// Required fields accepted by
/// [`OrganizationCustomerEmailSettings::new`](OrganizationCustomerEmailSettings::new).
#[derive(Debug, Clone)]
pub struct OrganizationCustomerEmailSettingsRequired {
    pub order_confirmation: bool,
    pub payment_method_expiration_reminder: bool,
    pub subscription_cancellation: bool,
    pub subscription_confirmation: bool,
    pub subscription_cycled: bool,
    pub subscription_cycled_after_trial: bool,
    pub subscription_past_due: bool,
    pub subscription_paused: bool,
    pub subscription_resumed: bool,
    pub subscription_renewal_reminder: bool,
    pub subscription_revoked: bool,
    pub subscription_trial_conversion_reminder: bool,
    pub subscription_uncanceled: bool,
    pub subscription_updated: bool,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationCustomerEmailSettings {
    pub order_confirmation: bool,
    pub payment_method_expiration_reminder: bool,
    pub subscription_cancellation: bool,
    pub subscription_confirmation: bool,
    pub subscription_cycled: bool,
    pub subscription_cycled_after_trial: bool,
    pub subscription_past_due: bool,
    pub subscription_paused: bool,
    pub subscription_resumed: bool,
    pub subscription_renewal_reminder: bool,
    pub subscription_revoked: bool,
    pub subscription_trial_conversion_reminder: bool,
    pub subscription_uncanceled: bool,
    pub subscription_updated: bool,
}
#[allow(clippy::type_complexity)]
impl OrganizationCustomerEmailSettings {
    pub fn new(required: OrganizationCustomerEmailSettingsRequired) -> Self {
        Self {
            order_confirmation: required.order_confirmation,
            payment_method_expiration_reminder: required.payment_method_expiration_reminder,
            subscription_cancellation: required.subscription_cancellation,
            subscription_confirmation: required.subscription_confirmation,
            subscription_cycled: required.subscription_cycled,
            subscription_cycled_after_trial: required.subscription_cycled_after_trial,
            subscription_past_due: required.subscription_past_due,
            subscription_paused: required.subscription_paused,
            subscription_resumed: required.subscription_resumed,
            subscription_renewal_reminder: required.subscription_renewal_reminder,
            subscription_revoked: required.subscription_revoked,
            subscription_trial_conversion_reminder: required.subscription_trial_conversion_reminder,
            subscription_uncanceled: required.subscription_uncanceled,
            subscription_updated: required.subscription_updated,
        }
    }
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct OrganizationDetailsInput {
    /// Description of digital products being sold.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub product_description: presence_rs::Presence<String>,
    /// Categories of products being sold.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub selling_categories: Option<Vec<String>>,
    /// Pricing models used by the organization.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub pricing_models: Option<Vec<String>>,
    /// Switching from another platform?
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub switching: Option<bool>,
    /// Which platform the organization is migrating from.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub switching_from: presence_rs::Presence<
        crate::v2027_01::organizations::enums::OrganizationDetailsInputSwitchingFrom,
    >,
}
#[allow(clippy::type_complexity)]
impl OrganizationDetailsInput {
    pub fn new() -> Self {
        Self::default()
    }

    /// Description of digital products being sold.
    #[allow(clippy::should_implement_trait)]
    pub fn product_description(mut self, value: impl Into<String>) -> Self {
        self.product_description = presence_rs::Presence::Some(value.into());
        self
    }

    /// Categories of products being sold.
    #[allow(clippy::should_implement_trait)]
    pub fn selling_categories(mut self, value: Vec<String>) -> Self {
        self.selling_categories = Some(value);
        self
    }

    /// Pricing models used by the organization.
    #[allow(clippy::should_implement_trait)]
    pub fn pricing_models(mut self, value: Vec<String>) -> Self {
        self.pricing_models = Some(value);
        self
    }

    /// Switching from another platform?
    #[allow(clippy::should_implement_trait)]
    pub fn switching(mut self, value: bool) -> Self {
        self.switching = Some(value);
        self
    }

    /// Which platform the organization is migrating from.
    #[allow(clippy::should_implement_trait)]
    pub fn switching_from(
        mut self,
        value: crate::v2027_01::organizations::enums::OrganizationDetailsInputSwitchingFrom,
    ) -> Self {
        self.switching_from = presence_rs::Presence::Some(value);
        self
    }
}
/// Required fields accepted by
/// [`OrganizationDisputeSettings::new`](OrganizationDisputeSettings::new).
#[derive(Debug, Clone)]
pub struct OrganizationDisputeSettingsRequired {
    pub auto_accept_below_amount: Option<i64>,
}
/// `auto_accept_below_amount` is in Polar's settlement currency (USD).
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationDisputeSettings {
    #[serde(
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_required_nullable"
    )]
    pub auto_accept_below_amount: Option<i64>,
}
#[allow(clippy::type_complexity)]
impl OrganizationDisputeSettings {
    pub fn new(required: OrganizationDisputeSettingsRequired) -> Self {
        Self { auto_accept_below_amount: required.auto_accept_below_amount }
    }
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct OrganizationDisputeSettingsUpdate {
    /// Concede disputes below this amount, in USD cents, without asking the
    /// organization. A dispute charged in another currency converts at the rate
    /// its payment settled at. `null` turns it off. The disputed amount and the
    /// processor's dispute fee are still deducted.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub auto_accept_below_amount: presence_rs::Presence<
        crate::v2027_01::organizations::newtypes::OrganizationDisputeSettingsAutoAcceptBelowAmount,
    >,
}
#[allow(clippy::type_complexity)]
impl OrganizationDisputeSettingsUpdate {
    pub fn new() -> Self {
        Self::default()
    }

    /// Concede disputes below this amount, in USD cents, without asking the
    /// organization. A dispute charged in another currency converts at the rate
    /// its payment settled at. `null` turns it off. The disputed amount and the
    /// processor's dispute fee are still deducted.
    #[allow(clippy::should_implement_trait)]
    pub fn auto_accept_below_amount(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationDisputeSettingsAutoAcceptBelowAmount,
    ) -> Self {
        self.auto_accept_below_amount = presence_rs::Presence::Some(value);
        self
    }
}
/// Required fields accepted by
/// [`OrganizationEmbedHosts::new`](OrganizationEmbedHosts::new).
#[derive(Debug, Clone)]
pub struct OrganizationEmbedHostsRequired {
    /// Hosts allowed to embed this organization's checkout. An entry is a host
    /// and an optional port, without a scheme: HTTPS is always allowed, and
    /// HTTP too for local hosts — `localhost`, any `.localhost` or `.local`
    /// name, and loopback or private addresses. `*.example.com` matches any
    /// subdomain, but not `example.com` itself. An app origin such as
    /// `chrome-extension://abcdef` carries its scheme, having no host to match
    /// on.
    pub hosts: Vec<String>,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationEmbedHosts {
    /// Hosts allowed to embed this organization's checkout. An entry is a host
    /// and an optional port, without a scheme: HTTPS is always allowed, and
    /// HTTP too for local hosts — `localhost`, any `.localhost` or `.local`
    /// name, and loopback or private addresses. `*.example.com` matches any
    /// subdomain, but not `example.com` itself. An app origin such as
    /// `chrome-extension://abcdef` carries its scheme, having no host to match
    /// on.
    pub hosts: Vec<String>,
}
#[allow(clippy::type_complexity)]
impl OrganizationEmbedHosts {
    pub fn new(required: OrganizationEmbedHostsRequired) -> Self {
        Self { hosts: required.hosts }
    }
}
/// Required fields accepted by
/// [`OrganizationEmbedHostsAdd::new`](OrganizationEmbedHostsAdd::new).
#[derive(Debug, Clone)]
pub struct OrganizationEmbedHostsAddRequired {
    /// Hosts allowed to embed this organization's checkout. An entry is a host
    /// and an optional port, without a scheme: HTTPS is always allowed, and
    /// HTTP too for local hosts — `localhost`, any `.localhost` or `.local`
    /// name, and loopback or private addresses. `*.example.com` matches any
    /// subdomain, but not `example.com` itself. An app origin such as
    /// `chrome-extension://abcdef` carries its scheme, having no host to match
    /// on.
    pub hosts: Vec<String>,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationEmbedHostsAdd {
    /// Hosts allowed to embed this organization's checkout. An entry is a host
    /// and an optional port, without a scheme: HTTPS is always allowed, and
    /// HTTP too for local hosts — `localhost`, any `.localhost` or `.local`
    /// name, and loopback or private addresses. `*.example.com` matches any
    /// subdomain, but not `example.com` itself. An app origin such as
    /// `chrome-extension://abcdef` carries its scheme, having no host to match
    /// on.
    pub hosts: Vec<String>,
}
#[allow(clippy::type_complexity)]
impl OrganizationEmbedHostsAdd {
    pub fn new(required: OrganizationEmbedHostsAddRequired) -> Self {
        Self { hosts: required.hosts }
    }
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct OrganizationFeatureSettings {
    /// If this organization has issue funding enabled
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub issue_funding_enabled: Option<bool>,
    /// If this organization has checkout localization enabled
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub checkout_localization_enabled: Option<bool>,
    /// Ordered list of metric slugs shown on the dashboard overview.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub overview_metrics: presence_rs::Presence<Vec<String>>,
    /// If this organization has access to reset proration behavior.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub reset_proration_behavior_enabled: Option<bool>,
    /// If this organization can create and finalize draft orders via the API
    /// (off-session charges against a saved payment method).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub off_session_charges_enabled: Option<bool>,
    /// Enables the slack shared channel benefit
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub slack_benefit_enabled: Option<bool>,
    /// If this organization has preview access to new features enabled
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub preview_access_enabled: Option<bool>,
    /// If this organization has single sign-on configuration enabled
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub sso_enabled: Option<bool>,
    /// If this organization can set a threshold below which Polar concedes
    /// disputes on its behalf.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub dispute_auto_accept_enabled: Option<bool>,
    /// If this organization can migrate its billing from another provider (e.g.
    /// Stripe) to Polar.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub merchant_migration_enabled: Option<bool>,
    /// If this organization can manage its configuration from a declarative
    /// config document.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub config_as_code_enabled: Option<bool>,
    /// If changes to this organization's products, benefits and meters create
    /// new versions, published as catalogs. Config as code implies it.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub catalog_versioning_enabled: Option<bool>,
    /// If this organization can use unique aggregation meters with reducer
    /// billing.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub reducer_unique_meters_enabled: Option<bool>,
}
#[allow(clippy::type_complexity)]
impl OrganizationFeatureSettings {
    pub fn new() -> Self {
        Self::default()
    }

    /// If this organization has issue funding enabled
    #[allow(clippy::should_implement_trait)]
    pub fn issue_funding_enabled(mut self, value: bool) -> Self {
        self.issue_funding_enabled = Some(value);
        self
    }

    /// If this organization has checkout localization enabled
    #[allow(clippy::should_implement_trait)]
    pub fn checkout_localization_enabled(mut self, value: bool) -> Self {
        self.checkout_localization_enabled = Some(value);
        self
    }

    /// Ordered list of metric slugs shown on the dashboard overview.
    #[allow(clippy::should_implement_trait)]
    pub fn overview_metrics(mut self, value: Vec<String>) -> Self {
        self.overview_metrics = presence_rs::Presence::Some(value);
        self
    }

    /// If this organization has access to reset proration behavior.
    #[allow(clippy::should_implement_trait)]
    pub fn reset_proration_behavior_enabled(mut self, value: bool) -> Self {
        self.reset_proration_behavior_enabled = Some(value);
        self
    }

    /// If this organization can create and finalize draft orders via the API
    /// (off-session charges against a saved payment method).
    #[allow(clippy::should_implement_trait)]
    pub fn off_session_charges_enabled(mut self, value: bool) -> Self {
        self.off_session_charges_enabled = Some(value);
        self
    }

    /// Enables the slack shared channel benefit
    #[allow(clippy::should_implement_trait)]
    pub fn slack_benefit_enabled(mut self, value: bool) -> Self {
        self.slack_benefit_enabled = Some(value);
        self
    }

    /// If this organization has preview access to new features enabled
    #[allow(clippy::should_implement_trait)]
    pub fn preview_access_enabled(mut self, value: bool) -> Self {
        self.preview_access_enabled = Some(value);
        self
    }

    /// If this organization has single sign-on configuration enabled
    #[allow(clippy::should_implement_trait)]
    pub fn sso_enabled(mut self, value: bool) -> Self {
        self.sso_enabled = Some(value);
        self
    }

    /// If this organization can set a threshold below which Polar concedes
    /// disputes on its behalf.
    #[allow(clippy::should_implement_trait)]
    pub fn dispute_auto_accept_enabled(mut self, value: bool) -> Self {
        self.dispute_auto_accept_enabled = Some(value);
        self
    }

    /// If this organization can migrate its billing from another provider (e.g.
    /// Stripe) to Polar.
    #[allow(clippy::should_implement_trait)]
    pub fn merchant_migration_enabled(mut self, value: bool) -> Self {
        self.merchant_migration_enabled = Some(value);
        self
    }

    /// If this organization can manage its configuration from a declarative
    /// config document.
    #[allow(clippy::should_implement_trait)]
    pub fn config_as_code_enabled(mut self, value: bool) -> Self {
        self.config_as_code_enabled = Some(value);
        self
    }

    /// If changes to this organization's products, benefits and meters create
    /// new versions, published as catalogs. Config as code implies it.
    #[allow(clippy::should_implement_trait)]
    pub fn catalog_versioning_enabled(mut self, value: bool) -> Self {
        self.catalog_versioning_enabled = Some(value);
        self
    }

    /// If this organization can use unique aggregation meters with reducer
    /// billing.
    #[allow(clippy::should_implement_trait)]
    pub fn reducer_unique_meters_enabled(mut self, value: bool) -> Self {
        self.reducer_unique_meters_enabled = Some(value);
        self
    }
}
/// Feature settings that organizations can update themselves.
///
/// Other feature settings are managed by Polar staff: they're ignored if
/// provided and keep their current value.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct OrganizationFeatureSettingsUpdate {
    /// If this organization has checkout localization enabled
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub checkout_localization_enabled: Option<bool>,
    /// Ordered list of metric slugs shown on the dashboard overview.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub overview_metrics: Option<Vec<String>>,
}
#[allow(clippy::type_complexity)]
impl OrganizationFeatureSettingsUpdate {
    pub fn new() -> Self {
        Self::default()
    }

    /// If this organization has checkout localization enabled
    #[allow(clippy::should_implement_trait)]
    pub fn checkout_localization_enabled(mut self, value: bool) -> Self {
        self.checkout_localization_enabled = Some(value);
        self
    }

    /// Ordered list of metric slugs shown on the dashboard overview.
    #[allow(clippy::should_implement_trait)]
    pub fn overview_metrics(mut self, value: Vec<String>) -> Self {
        self.overview_metrics = Some(value);
        self
    }
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct OrganizationIndividualLegalEntitySchema {
    pub r#type: monostate::MustBe!("individual"),
}
#[allow(clippy::type_complexity)]
impl OrganizationIndividualLegalEntitySchema {
    pub fn new() -> Self {
        Self::default()
    }
}
/// Required fields accepted by
/// [`OrganizationSubscriptionSettingsInput::new`](OrganizationSubscriptionSettingsInput::new).
#[derive(Debug, Clone)]
pub struct OrganizationSubscriptionSettingsInputRequired {
    pub allow_multiple_subscriptions: bool,
    pub proration_behavior: crate::v2027_01::organizations::unions::OrganizationSubscriptionSettingsInputProrationBehaviorUnion,
    pub benefit_revocation_grace_period: i64,
    pub prevent_trial_abuse: bool,
    pub allow_customer_updates: bool,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationSubscriptionSettingsInput {
    pub allow_multiple_subscriptions: bool,
    pub proration_behavior: crate::v2027_01::organizations::unions::OrganizationSubscriptionSettingsInputProrationBehaviorUnion,
    pub benefit_revocation_grace_period: i64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub trial_ended_reactivation_period: Option<
        crate::v2027_01::organizations::newtypes::OrganizationSubscriptionSettingsInputTrialEndedReactivationPeriod,
    >,
    pub prevent_trial_abuse: bool,
    pub allow_customer_updates: bool,
}
#[allow(clippy::type_complexity)]
impl OrganizationSubscriptionSettingsInput {
    pub fn new(required: OrganizationSubscriptionSettingsInputRequired) -> Self {
        Self {
            allow_multiple_subscriptions: required.allow_multiple_subscriptions,
            proration_behavior: required.proration_behavior,
            benefit_revocation_grace_period: required.benefit_revocation_grace_period,
            trial_ended_reactivation_period: None,
            prevent_trial_abuse: required.prevent_trial_abuse,
            allow_customer_updates: required.allow_customer_updates,
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn trial_ended_reactivation_period(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationSubscriptionSettingsInputTrialEndedReactivationPeriod,
    ) -> Self {
        self.trial_ended_reactivation_period = Some(value);
        self
    }
}
/// Required fields accepted by
/// [`OrganizationSubscriptionSettingsOutput::new`](OrganizationSubscriptionSettingsOutput::new).
#[derive(Debug, Clone)]
pub struct OrganizationSubscriptionSettingsOutputRequired {
    pub allow_multiple_subscriptions: bool,
    pub proration_behavior: crate::v2027_01::organizations::unions::OrganizationSubscriptionSettingsOutputProrationBehaviorUnion,
    pub benefit_revocation_grace_period: i64,
    pub trial_ended_reactivation_period: crate::v2027_01::organizations::newtypes::OrganizationSubscriptionSettingsOutputTrialEndedReactivationPeriod,
    pub prevent_trial_abuse: bool,
    pub allow_customer_updates: bool,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
pub struct OrganizationSubscriptionSettingsOutput {
    pub allow_multiple_subscriptions: bool,
    pub proration_behavior: crate::v2027_01::organizations::unions::OrganizationSubscriptionSettingsOutputProrationBehaviorUnion,
    pub benefit_revocation_grace_period: i64,
    pub trial_ended_reactivation_period: crate::v2027_01::organizations::newtypes::OrganizationSubscriptionSettingsOutputTrialEndedReactivationPeriod,
    pub prevent_trial_abuse: bool,
    pub allow_customer_updates: bool,
}
#[allow(clippy::type_complexity)]
impl OrganizationSubscriptionSettingsOutput {
    pub fn new(required: OrganizationSubscriptionSettingsOutputRequired) -> Self {
        Self {
            allow_multiple_subscriptions: required.allow_multiple_subscriptions,
            proration_behavior: required.proration_behavior,
            benefit_revocation_grace_period: required.benefit_revocation_grace_period,
            trial_ended_reactivation_period: required.trial_ended_reactivation_period,
            prevent_trial_abuse: required.prevent_trial_abuse,
            allow_customer_updates: required.allow_customer_updates,
        }
    }
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(Default)]
pub struct OrganizationUpdate {
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub name: Option<crate::v2027_01::organizations::newtypes::OrganizationName>,
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub avatar_url:
        presence_rs::Presence<crate::v2027_01::organizations::newtypes::OrganizationAvatarUrl>,
    /// Public support email.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub email: presence_rs::Presence<String>,
    /// Official website of the organization.
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub website:
        presence_rs::Presence<crate::v2027_01::organizations::newtypes::OrganizationWebsite>,
    /// Additional, private, business details Polar needs about active
    /// organizations for compliance (KYC).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub details: Option<crate::v2027_01::organizations::types::OrganizationDetailsInput>,
    /// Two-letter country code (ISO 3166-1 alpha-2).
    #[serde(default, skip_serializing_if = "presence_rs::Presence::is_absent")]
    pub country: presence_rs::Presence<crate::v2027_01::common::enums::CountryAlpha2Input>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub feature_settings:
        Option<crate::v2027_01::organizations::types::OrganizationFeatureSettingsUpdate>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub subscription_settings:
        Option<crate::v2027_01::organizations::types::OrganizationSubscriptionSettingsInput>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub customer_email_settings:
        Option<crate::v2027_01::organizations::types::OrganizationCustomerEmailSettings>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub customer_portal_settings:
        Option<crate::v2027_01::common::types::OrganizationCustomerPortalSettings>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub dispute_settings:
        Option<crate::v2027_01::organizations::types::OrganizationDisputeSettingsUpdate>,
    /// Default presentment currency for the organization
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub default_presentment_currency: Option<crate::v2027_01::common::enums::PresentmentCurrency>,
    /// Default tax behavior applied on products.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub default_tax_behavior: Option<crate::v2027_01::common::enums::TaxBehaviorOption>,
    /// Whether members must access this organization through its SSO
    /// connection. Turning this on requires an active SSO session for this
    /// organization and at least one enabled SSO connection.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "crate::v2027_01::common::serde_helpers::deserialize_optional_value"
    )]
    pub sso_enforced: Option<bool>,
}
#[allow(clippy::type_complexity)]
impl OrganizationUpdate {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(clippy::should_implement_trait)]
    pub fn name(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationName,
    ) -> Self {
        self.name = Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn avatar_url(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationAvatarUrl,
    ) -> Self {
        self.avatar_url = presence_rs::Presence::Some(value);
        self
    }

    /// Public support email.
    #[allow(clippy::should_implement_trait)]
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = presence_rs::Presence::Some(value.into());
        self
    }

    /// Official website of the organization.
    #[allow(clippy::should_implement_trait)]
    pub fn website(
        mut self,
        value: crate::v2027_01::organizations::newtypes::OrganizationWebsite,
    ) -> Self {
        self.website = presence_rs::Presence::Some(value);
        self
    }

    /// Additional, private, business details Polar needs about active
    /// organizations for compliance (KYC).
    #[allow(clippy::should_implement_trait)]
    pub fn details(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationDetailsInput,
    ) -> Self {
        self.details = Some(value);
        self
    }

    /// Two-letter country code (ISO 3166-1 alpha-2).
    #[allow(clippy::should_implement_trait)]
    pub fn country(mut self, value: crate::v2027_01::common::enums::CountryAlpha2Input) -> Self {
        self.country = presence_rs::Presence::Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn feature_settings(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationFeatureSettingsUpdate,
    ) -> Self {
        self.feature_settings = Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn subscription_settings(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationSubscriptionSettingsInput,
    ) -> Self {
        self.subscription_settings = Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn customer_email_settings(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationCustomerEmailSettings,
    ) -> Self {
        self.customer_email_settings = Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn customer_portal_settings(
        mut self,
        value: crate::v2027_01::common::types::OrganizationCustomerPortalSettings,
    ) -> Self {
        self.customer_portal_settings = Some(value);
        self
    }

    #[allow(clippy::should_implement_trait)]
    pub fn dispute_settings(
        mut self,
        value: crate::v2027_01::organizations::types::OrganizationDisputeSettingsUpdate,
    ) -> Self {
        self.dispute_settings = Some(value);
        self
    }

    /// Default presentment currency for the organization
    #[allow(clippy::should_implement_trait)]
    pub fn default_presentment_currency(
        mut self,
        value: crate::v2027_01::common::enums::PresentmentCurrency,
    ) -> Self {
        self.default_presentment_currency = Some(value);
        self
    }

    /// Default tax behavior applied on products.
    #[allow(clippy::should_implement_trait)]
    pub fn default_tax_behavior(
        mut self,
        value: crate::v2027_01::common::enums::TaxBehaviorOption,
    ) -> Self {
        self.default_tax_behavior = Some(value);
        self
    }

    /// Whether members must access this organization through its SSO
    /// connection. Turning this on requires an active SSO session for this
    /// organization and at least one enabled SSO connection.
    #[allow(clippy::should_implement_trait)]
    pub fn sso_enforced(mut self, value: bool) -> Self {
        self.sso_enforced = Some(value);
        self
    }
}
/// Required fields accepted by
/// [`SsoEnforcementRequiresConnection::new`](SsoEnforcementRequiresConnection::new).
#[derive(Debug, Clone)]
pub struct SsoEnforcementRequiresConnectionRequired {
    pub detail: String,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct SsoEnforcementRequiresConnection {
    pub error: monostate::MustBe!("SSOEnforcementRequiresConnection"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl SsoEnforcementRequiresConnection {
    pub fn new(required: SsoEnforcementRequiresConnectionRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
/// Required fields accepted by
/// [`SsoRequiresVerifiedDomain::new`](SsoRequiresVerifiedDomain::new).
#[derive(Debug, Clone)]
pub struct SsoRequiresVerifiedDomainRequired {
    pub detail: String,
}
/// A data type of the `organizations` resource.
#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
#[allow(clippy::type_complexity)]
#[serde(deny_unknown_fields)]
#[derive(thiserror::Error)]
#[error("{self:?}")]
pub struct SsoRequiresVerifiedDomain {
    pub error: monostate::MustBe!("SSORequiresVerifiedDomain"),
    pub detail: String,
}
#[allow(clippy::type_complexity)]
impl SsoRequiresVerifiedDomain {
    pub fn new(required: SsoRequiresVerifiedDomainRequired) -> Self {
        Self { error: Default::default(), detail: required.detail }
    }
}
