//! The `revoke` operation on the `subscriptions` resource.
use http_body_util::BodyExt;

use crate::v2026_10::{
    client::{PolarClient, RequestBody, RequestOptions},
    error::{BuildRequestError, RequestFailure},
};
/// Errors returned by the `revoke` operation on the `subscriptions` resource.
#[derive(Debug, thiserror::Error)]
pub enum SubscriptionsRevokeError<TransportError> {
    #[error("HTTP transport failed: {0}")]
    Transport(#[source] TransportError),
    #[error("failed to build request: {0}")]
    BuildRequest(#[source] crate::v2026_10::error::BuildRequestError),
    #[error("failed to read response body: {0}")]
    ReadBody(#[source] tower::BoxError),
    #[error("failed to decode response: {0}")]
    DecodeResponse(#[source] serde_json::Error),
    /// A documented error status without a response schema.
    #[error("HTTP error status: {status}")]
    HttpStatus { status: http::StatusCode, body: bytes::Bytes },
    #[error("unexpected HTTP status: {status}")]
    UnexpectedStatus { status: http::StatusCode, body: bytes::Bytes },
    #[error("request timed out")]
    Timeout(#[source] tokio::time::error::Elapsed),
    /// This subscription is already revoked.
    #[error("{message}: {0}", message = "This subscription is already revoked.")]
    AlreadyCanceledSubscription(
        #[source] crate::v2026_10::subscriptions::types::AlreadyCanceledSubscription,
    ),
    /// Subscription not found.
    #[error("{message}: {0}", message = "Subscription not found.")]
    ResourceNotFound(#[source] crate::v2026_10::common::types::ResourceNotFound),
    /// Subscription is pending an update.
    #[error("{message}: {0}", message = "Subscription is pending an update.")]
    SubscriptionLocked(#[source] crate::v2026_10::subscriptions::types::SubscriptionLocked),
    /// Validation Error
    #[error("{message}: {0}", message = "Validation Error")]
    HttpValidationError(#[source] crate::v2026_10::common::types::HttpValidationError),
}
pub(super) type SubscriptionsRevokeErrors = (
    crate::v2026_10::error::RequestFailure,
    crate::v2026_10::subscriptions::types::AlreadyCanceledSubscription,
    crate::v2026_10::common::types::ResourceNotFound,
    crate::v2026_10::subscriptions::types::SubscriptionLocked,
    crate::v2026_10::common::types::HttpValidationError,
);
impl<T> From<eros::ErrorUnion<SubscriptionsRevokeErrors>> for SubscriptionsRevokeError<T> {
    fn from(error: eros::ErrorUnion<SubscriptionsRevokeErrors>) -> Self {
        match error.into_enum() {
            eros::E5::A(error) => match error {
                crate::v2026_10::error::RequestFailure::BuildRequest(error) => {
                    Self::BuildRequest(error)
                }
                crate::v2026_10::error::RequestFailure::ReadBody(error) => Self::ReadBody(error),
                crate::v2026_10::error::RequestFailure::DecodeResponse(error) => {
                    Self::DecodeResponse(error)
                }
                crate::v2026_10::error::RequestFailure::HttpStatus { status, body } => {
                    Self::HttpStatus { status, body }
                }
                crate::v2026_10::error::RequestFailure::UnexpectedStatus { status, body } => {
                    Self::UnexpectedStatus { status, body }
                }
                crate::v2026_10::error::RequestFailure::Timeout(error) => Self::Timeout(error),
            },
            eros::E5::B(error) => Self::AlreadyCanceledSubscription(error),
            eros::E5::C(error) => Self::ResourceNotFound(error),
            eros::E5::D(error) => Self::SubscriptionLocked(error),
            eros::E5::E(error) => Self::HttpValidationError(error),
        }
    }
}
impl<T> SubscriptionsRevokeError<T> {
    pub(super) fn from_failure(error: crate::v2026_10::error::RequestFailure) -> Self {
        let union: eros::ErrorUnion<SubscriptionsRevokeErrors> = eros::ErrorUnion::new(error);
        union.into()
    }
}
/// Revoke a subscription, i.e cancel immediately.
///
/// **Scopes**: `subscriptions:write`
///
/// **Token subjects**: `Organization` `Platform` `User`
///
/// **Attributes**: destructive, idempotent
pub struct SubscriptionsRevoke<'a, ClientService> {
    pub(super) client: &'a PolarClient<ClientService>,
    pub(super) id: crate::v2026_10::common::ids::SubscriptionId,
    pub(super) options: RequestOptions,
}
impl<'a, ClientService> SubscriptionsRevoke<'a, ClientService> {
    pub(crate) fn build_request(&self) -> Result<http::Request<RequestBody>, BuildRequestError> {
        let path = format!("v1/subscriptions/{}", self.id);
        self.client.build_request(http::Method::DELETE, &path, None, &self.options)
    }

    pub fn options(mut self, options: RequestOptions) -> Self {
        self.options = options;
        self
    }
}
impl<'a, ClientService, Body> SubscriptionsRevoke<'a, ClientService>
where
    ClientService:
        tower::Service<http::Request<RequestBody>, Response = http::Response<Body>> + Clone,
    Body: http_body::Body<Data = bytes::Bytes>,
    Body::Error: Into<tower::BoxError>,
{
    async fn execute(
        self,
    ) -> Result<
        crate::v2026_10::subscriptions::types::Subscription,
        SubscriptionsRevokeError<ClientService::Error>,
    > {
        let request = self.build_request().map_err(|error| {
            SubscriptionsRevokeError::from_failure(RequestFailure::BuildRequest(error))
        })?;
        let response =
            self.client.send(request).await.map_err(SubscriptionsRevokeError::Transport)?;
        let result: eros::Result<_, SubscriptionsRevokeErrors> = async {
            let response_code = response.status();
            let body_slice = response
                .into_body()
                .collect()
                .await
                .map_err(|error| eros::ErrorUnion::new(RequestFailure::ReadBody(error.into())))?
                .to_bytes();
            match response_code {
                http::StatusCode::OK => serde_json::from_slice::<
                    crate::v2026_10::subscriptions::types::Subscription,
                >(&body_slice)
                .map_err(|error| eros::ErrorUnion::new(RequestFailure::DecodeResponse(error))),
                http::StatusCode::FORBIDDEN => {
                    let error = serde_json::from_slice::<
                        crate::v2026_10::subscriptions::types::AlreadyCanceledSubscription,
                    >(&body_slice)
                    .map_err(|error| {
                        eros::ErrorUnion::new(RequestFailure::DecodeResponse(error))
                    })?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::NOT_FOUND => {
                    let error = serde_json::from_slice::<
                        crate::v2026_10::common::types::ResourceNotFound,
                    >(&body_slice)
                    .map_err(|error| {
                        eros::ErrorUnion::new(RequestFailure::DecodeResponse(error))
                    })?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::CONFLICT => {
                    let error = serde_json::from_slice::<
                        crate::v2026_10::subscriptions::types::SubscriptionLocked,
                    >(&body_slice)
                    .map_err(|error| {
                        eros::ErrorUnion::new(RequestFailure::DecodeResponse(error))
                    })?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::UNPROCESSABLE_ENTITY => {
                    let error = serde_json::from_slice::<
                        crate::v2026_10::common::types::HttpValidationError,
                    >(&body_slice)
                    .map_err(|error| {
                        eros::ErrorUnion::new(RequestFailure::DecodeResponse(error))
                    })?;
                    Err(eros::ErrorUnion::new(error))
                }
                _ => Err(eros::ErrorUnion::new(RequestFailure::UnexpectedStatus {
                    status: response_code,
                    body: body_slice,
                })),
            }
        }
        .await;
        result.map_err(Into::into)
    }

    pub async fn send(
        self,
    ) -> Result<
        crate::v2026_10::subscriptions::types::Subscription,
        SubscriptionsRevokeError<ClientService::Error>,
    > {
        let duration = self.options.timeout.unwrap_or_else(|| self.client.default_timeout());
        tokio::time::timeout(duration, self.execute()).await.map_err(|error| {
            SubscriptionsRevokeError::from_failure(RequestFailure::Timeout(error))
        })?
    }
}
impl<'a, ClientService, Body> std::future::IntoFuture for SubscriptionsRevoke<'a, ClientService>
where
    ClientService:
        tower::Service<http::Request<RequestBody>, Response = http::Response<Body>> + Clone + 'a,
    ClientService::Future: 'a,
    ClientService::Error: 'a,
    Body: http_body::Body<Data = bytes::Bytes> + 'a,
    Body::Error: Into<tower::BoxError>,
{
    type IntoFuture = std::pin::Pin<Box<dyn std::future::Future<Output = Self::Output> + 'a>>;
    type Output = Result<
        crate::v2026_10::subscriptions::types::Subscription,
        SubscriptionsRevokeError<ClientService::Error>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}
