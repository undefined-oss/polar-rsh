//! Operations and data types for the `license_keys` resource.
//!
//! The entry point is [`LicenseKeys`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.license_keys().activate()`.
//!
//! # Operations
//!
//! - [`activate`](activate) — Activate a license key instance.
//! - [`deactivate`](deactivate) — Deactivate a license key instance.
//! - [`get`](get) — Get a license key.
//! - [`get_activation`](get_activation) — Get a license key activation.
//! - [`list`](list) — Get license keys connected to the given organization &
//!   filters.
//! - [`rotate`](rotate) — Rotate a license key.
//! - [`update`](update) — Update a license key.
//! - [`validate`](validate) — Validate a license key.
pub mod activate;
pub mod deactivate;
pub mod enums;
pub mod get;
pub mod get_activation;
pub mod list;
pub mod newtypes;
pub mod rotate;
pub mod types;
pub mod unions;
pub mod update;
pub mod validate;
pub use self::{
    activate::*, deactivate::*, get::*, get_activation::*, list::*, rotate::*, update::*,
    validate::*,
};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct LicenseKeys<'a, ClientService> {
    client: &'a crate::v2026_10::client::PolarClient<ClientService>,
}
impl<'a, ClientService> LicenseKeys<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_10::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Activate a license key instance.
    ///
    /// **Scopes**: `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn activate(
        &self,
        payload: crate::v2026_10::license_keys::types::LicenseKeyActivate,
    ) -> crate::v2026_10::license_keys::LicenseKeysActivate<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysActivate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// Deactivate a license key instance.
    ///
    /// **Scopes**: `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn deactivate(
        &self,
        payload: crate::v2026_10::license_keys::types::LicenseKeyDeactivate,
    ) -> crate::v2026_10::license_keys::LicenseKeysDeactivate<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysDeactivate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }

    /// Get a license key.
    ///
    /// **Scopes**: `license_keys:read` `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get(
        &self,
        id: crate::v2026_10::common::ids::LicenseKeyId,
    ) -> crate::v2026_10::license_keys::LicenseKeysGet<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysGet {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// Get a license key activation.
    ///
    /// **Scopes**: `license_keys:read` `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn get_activation(
        &self,
        id: crate::v2026_10::common::ids::LicenseKeyId,
        activation_id: crate::v2026_10::common::ids::ActivationId,
    ) -> crate::v2026_10::license_keys::LicenseKeysGetActivation<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysGetActivation {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
            activation_id,
        }
    }

    /// Get license keys connected to the given organization & filters.
    ///
    /// **Scopes**: `license_keys:read` `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_10::license_keys::LicenseKeysList<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysList {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Rotate a license key.
    ///
    /// Generates a new key string for the same license key record. The previous
    /// key string immediately stops validating. Status, usage, limits, expiry,
    /// and activations are preserved.
    ///
    /// **Scopes**: `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn rotate(
        &self,
        id: crate::v2026_10::common::ids::LicenseKeyId,
    ) -> crate::v2026_10::license_keys::LicenseKeysRotate<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysRotate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
        }
    }

    /// Update a license key.
    ///
    /// **Scopes**: `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive
    pub fn update(
        &self,
        id: crate::v2026_10::common::ids::LicenseKeyId,
        payload: crate::v2026_10::license_keys::types::LicenseKeyUpdate,
    ) -> crate::v2026_10::license_keys::LicenseKeysUpdate<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysUpdate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            id,
            payload,
        }
    }

    /// Validate a license key.
    ///
    /// **Scopes**: `license_keys:write`
    ///
    /// **Token subjects**: `Organization` `Platform` `User`
    pub fn validate(
        &self,
        payload: crate::v2026_10::license_keys::types::LicenseKeyValidate,
    ) -> crate::v2026_10::license_keys::LicenseKeysValidate<'a, ClientService> {
        crate::v2026_10::license_keys::LicenseKeysValidate {
            client: self.client,
            options: crate::v2026_10::client::RequestOptions::default(),
            payload,
        }
    }
}
