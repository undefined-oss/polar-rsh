//! The credential and the API version Outpost names: what the module owns
//! instead of depending on a generated API version.

/// The API version Outpost names in its requests' `Polar-Version` header.
///
/// Outpost rides its own routes (`/v1/outpost/...`), independent of the
/// generated API versions: this constant is the version those routes were
/// ported against, not a feature the module depends on. A fleet running
/// another version overrides it with
/// [`OutpostBuilder::polar_version`](super::client::OutpostBuilder::polar_version).
pub const POLAR_VERSION: &str = "2026-10";

/// A bearer credential for Outpost, built from the same raw token the
/// generated clients' `AccessToken` types wrap.
///
/// [`Debug`](std::fmt::Debug) and [`Display`](std::fmt::Display) redact the
/// credential; [`Self::to_header`] uses its actual value.
#[derive(Clone, PartialEq, Eq)]
pub struct AccessToken(String);
/// The error [`AccessToken::try_new`] raises for an empty token.
#[derive(Debug, PartialEq, Eq)]
pub struct AccessTokenValidationError;
impl std::fmt::Display for AccessTokenValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("access token can't be empty")
    }
}
impl std::error::Error for AccessTokenValidationError {}
impl AccessToken {
    /// Prefix a nonempty raw token with `Bearer `.
    ///
    /// HTTP header validation is deferred to [`Self::to_header`].
    ///
    /// # Errors
    /// Returns [`AccessTokenValidationError`] if `token` is empty.
    pub fn try_new(token: &str) -> Result<Self, AccessTokenValidationError> {
        if token.is_empty() {
            return Err(AccessTokenValidationError);
        }
        Ok(Self(format!("Bearer {token}")))
    }

    /// Convert the credential into an authorization header marked as
    /// sensitive.
    ///
    /// # Errors
    /// Returns an error if the credential contains invalid HTTP header
    /// characters.
    pub fn to_header(&self) -> Result<http::HeaderValue, http::header::InvalidHeaderValue> {
        let mut header = http::HeaderValue::from_str(&self.0)?;
        header.set_sensitive(true);
        Ok(header)
    }
}
impl std::fmt::Display for AccessToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Bearer [REDACTED]")
    }
}
impl std::fmt::Debug for AccessToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Bearer [REDACTED]")
    }
}
impl TryFrom<String> for AccessToken {
    type Error = AccessTokenValidationError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        AccessToken::try_new(value.as_ref())
    }
}
impl core::str::FromStr for AccessToken {
    type Err = AccessTokenValidationError;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        AccessToken::try_new(value)
    }
}
