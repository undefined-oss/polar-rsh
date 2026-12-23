//! Operations and data types for the `files` resource.
//!
//! The entry point is [`Files`], reached through the accessors on
//! [`PolarClient`](super::client::PolarClient), for example
//! `client.files().create()`.
//!
//! # Operations
//!
//! - [`create`](create) — Create a file.
//! - [`delete`](delete) — Delete a file.
//! - [`list`](list) — List files.
//! - [`update`](update) — Update a file.
//! - [`uploaded`](uploaded) — Complete a file upload.
pub mod create;
pub mod delete;
pub mod list;
pub mod newtypes;
pub mod types;
pub mod unions;
pub mod update;
pub mod uploaded;
pub use self::{create::*, delete::*, list::*, update::*, uploaded::*};
/// Operations on this resource. See the [module documentation](self) for the
/// available operations and how to reach them.
pub struct Files<'a, ClientService> {
    client: &'a crate::v2026_04::client::PolarClient<ClientService>,
}
impl<'a, ClientService> Files<'a, ClientService> {
    pub(crate) fn new(client: &'a crate::v2026_04::client::PolarClient<ClientService>) -> Self {
        Self { client }
    }

    /// Create a file.
    ///
    /// **Scopes**: `files:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn create(
        &self,
        payload: crate::v2026_04::files::unions::FileCreate,
    ) -> crate::v2026_04::files::FilesCreate<'a, ClientService> {
        crate::v2026_04::files::FilesCreate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            payload,
        }
    }

    /// Delete a file.
    ///
    /// **Scopes**: `files:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: destructive, idempotent
    pub fn delete(
        &self,
        id: crate::v2026_04::common::ids::FileId,
    ) -> crate::v2026_04::files::FilesDelete<'a, ClientService> {
        crate::v2026_04::files::FilesDelete {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
        }
    }

    /// List files.
    ///
    /// **Scopes**: `files:read` `files:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    ///
    /// **Attributes**: idempotent, read-only
    pub fn list(&self) -> crate::v2026_04::files::FilesList<'a, ClientService> {
        crate::v2026_04::files::FilesList {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            params: None,
        }
    }

    /// Update a file.
    ///
    /// **Scopes**: `files:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn update(
        &self,
        id: crate::v2026_04::common::ids::FileId,
        payload: crate::v2026_04::files::types::FilePatch,
    ) -> crate::v2026_04::files::FilesUpdate<'a, ClientService> {
        crate::v2026_04::files::FilesUpdate {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }

    /// Complete a file upload.
    ///
    /// **Scopes**: `files:write`
    ///
    /// **Token subjects**: `Agent` `Organization` `Platform` `User`
    pub fn uploaded(
        &self,
        id: crate::v2026_04::common::ids::FileId,
        payload: crate::v2026_04::files::types::FileUploadCompleted,
    ) -> crate::v2026_04::files::FilesUploaded<'a, ClientService> {
        crate::v2026_04::files::FilesUploaded {
            client: self.client,
            options: crate::v2026_04::client::RequestOptions::default(),
            id,
            payload,
        }
    }
}
