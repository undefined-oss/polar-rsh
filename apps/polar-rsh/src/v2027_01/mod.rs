//! The Polar `2027-01` API.
//!
//! Build a [`PolarClient`](client::PolarClient) with an access token and a
//! Tower-compatible HTTP service, then reach a resource through its
//! accessor:
//!
//! ```rust
//! use polar_rsh::v2027_01::client::{AccessToken, PolarClient};
//!
//! # fn main() -> Result<(), Box<dyn std::error::Error>> {
//! let client = PolarClient::builder("polar_oat_xxx".parse::<AccessToken>()?)
//!     // `()` is a placeholder transport; supply your own `tower::Service`.
//!     .build_with(())?;
//! # Ok(())
//! # }
//! ```
//!
//! Every resource module groups its operations, parameters, errors, and
//! data types, and documents its entry point:
//!
//! # Resources
//!
//! - [`BenefitGrants`](benefit_grants::BenefitGrants) — The `benefit grants`
//!   resource.
//! - [`Benefits`](benefits::Benefits) — The `benefits` resource.
//! - [`CheckoutLinks`](checkout_links::CheckoutLinks) — The `checkout links`
//!   resource.
//! - [`Checkouts`](checkouts::Checkouts) — The `checkouts` resource.
//! - [`common`](common) — Types shared across resources.
//! - [`CustomFields`](custom_fields::CustomFields) — The `custom fields`
//!   resource.
//! - [`CustomerMeters`](customer_meters::CustomerMeters) — The `customer
//!   meters` resource.
//! - [`CustomerPortal`](customer_portal::CustomerPortal) — The `customer
//!   portal` resource.
//! - [`CustomerSeats`](customer_seats::CustomerSeats) — The `customer seats`
//!   resource.
//! - [`customer_session`](customer_session) — Data types of the `customer
//!   session` resource.
//! - [`CustomerSessions`](customer_sessions::CustomerSessions) — The `customer
//!   sessions` resource.
//! - [`Customers`](customers::Customers) — The `customers` resource.
//! - [`Discounts`](discounts::Discounts) — The `discounts` resource.
//! - [`Disputes`](disputes::Disputes) — The `disputes` resource.
//! - [`downloadables`](downloadables) — Data types of the `downloadables`
//!   resource.
//! - [`EventTypes`](event_types::EventTypes) — The `event types` resource.
//! - [`Events`](events::Events) — The `events` resource.
//! - [`Files`](files::Files) — The `files` resource.
//! - [`LicenseKeys`](license_keys::LicenseKeys) — The `license keys` resource.
//! - [`members`](members) — Data types of the `members` resource.
//! - [`Meters`](meters::Meters) — The `meters` resource.
//! - [`MetricsResource`](metrics::MetricsResource) — The `metrics` resource.
//! - [`Oauth2`](oauth2::Oauth2) — The `oauth2` resource.
//! - [`Orders`](orders::Orders) — The `orders` resource.
//! - [`OrganizationDomains`](organization_domains::OrganizationDomains) — The
//!   `organization domains` resource.
//! - [`Organizations`](organizations::Organizations) — The `organizations`
//!   resource.
//! - [`pagination`](pagination) — Pagination envelopes and the page limit type.
//! - [`Payments`](payments::Payments) — The `payments` resource.
//! - [`PlatformWebhooks`](platform_webhooks::PlatformWebhooks) — The `platform
//!   webhooks` resource.
//! - [`Products`](products::Products) — The `products` resource.
//! - [`Refunds`](refunds::Refunds) — The `refunds` resource.
//! - [`seats`](seats) — Data types of the `seats` resource.
//! - [`Subscriptions`](subscriptions::Subscriptions) — The `subscriptions`
//!   resource.
//! - [`Webhooks`](webhooks::Webhooks) — The `webhooks` resource.
pub mod benefit_grants;
pub mod benefits;
pub mod checkout_links;
pub mod checkouts;
pub mod client;
pub mod common;
pub mod custom_fields;
pub mod customer_meters;
pub mod customer_portal;
pub mod customer_seats;
pub mod customer_session;
pub mod customer_sessions;
pub mod customers;
pub mod discounts;
pub mod disputes;
pub mod downloadables;
pub mod error;
pub mod event_types;
pub mod events;
pub mod files;
pub mod license_keys;
pub mod members;
pub mod meters;
pub mod metrics;
pub mod oauth2;
pub mod orders;
pub mod organization_domains;
pub mod organizations;
pub mod pagination;
pub(crate) mod path;
pub mod payments;
pub mod platform_webhooks;
pub mod products;
pub mod query;
pub mod refunds;
pub mod seats;
pub mod subscriptions;
pub mod webhooks;
