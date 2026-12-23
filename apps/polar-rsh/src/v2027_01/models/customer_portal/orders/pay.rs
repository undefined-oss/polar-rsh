use http_body_util::BodyExt;

use crate::v2027_01::{
    client::{PolarClient, RequestBody, RequestOptions},
    error::{BuildRequestError, RequestFailure},
};
#[derive(Debug, thiserror::Error)]
pub enum CustomerPortalOrdersPayError<TransportError> {
    #[error("HTTP transport failed: {0}")]
    Transport(#[source] TransportError),
    #[error("failed to build request: {0}")]
    BuildRequest(#[source] crate::v2027_01::error::BuildRequestError),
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
    /// Payment failed.
    #[error("{message}: {0}", message = "Payment failed.")]
    PaymentError(#[source] crate::v2027_01::models::common::types::PaymentError),
    /// The organization can't accept this payment.
    #[error("{message}: {0}", message = "The organization can't accept this payment.")]
    PaymentNotReady(#[source] crate::v2027_01::models::common::types::PaymentNotReady),
    /// Order not found.
    #[error("{message}: {0}", message = "Order not found.")]
    ResourceNotFound(#[source] crate::v2027_01::models::common::types::ResourceNotFound),
    /// Order is not eligible for retry or payment is already in progress.
    #[error(
        "{message}: {0}",
        message = "Order is not eligible for retry or payment is already in progress."
    )]
    OrderNotEligibleForRetry(
        #[source] crate::v2027_01::models::orders::types::OrderNotEligibleForRetry,
    ),
    /// Order is not eligible for retry or payment is already in progress.
    #[error(
        "{message}: {0}",
        message = "Order is not eligible for retry or payment is already in progress."
    )]
    PaymentAlreadyInProgress(
        #[source] crate::v2027_01::models::orders::types::PaymentAlreadyInProgress,
    ),
    /// Manual retry limit exceeded.
    #[error("{message}: {0}", message = "Manual retry limit exceeded.")]
    ManualRetryLimitExceeded(
        #[source] crate::v2027_01::models::orders::types::ManualRetryLimitExceeded,
    ),
    /// Validation Error
    #[error("{message}: {0}", message = "Validation Error")]
    HttpValidationError(#[source] crate::v2027_01::models::common::types::HttpValidationError),
}
pub(super) type CustomerPortalOrdersPayErrors = (
    crate::v2027_01::error::RequestFailure,
    crate::v2027_01::models::common::types::PaymentError,
    crate::v2027_01::models::common::types::PaymentNotReady,
    crate::v2027_01::models::common::types::ResourceNotFound,
    crate::v2027_01::models::orders::types::OrderNotEligibleForRetry,
    crate::v2027_01::models::orders::types::PaymentAlreadyInProgress,
    crate::v2027_01::models::orders::types::ManualRetryLimitExceeded,
    crate::v2027_01::models::common::types::HttpValidationError,
);
impl<T> From<eros::ErrorUnion<CustomerPortalOrdersPayErrors>> for CustomerPortalOrdersPayError<T> {
    fn from(error: eros::ErrorUnion<CustomerPortalOrdersPayErrors>) -> Self {
        match error.into_enum() {
            eros::E8::A(error) => match error {
                crate::v2027_01::error::RequestFailure::BuildRequest(error) => {
                    Self::BuildRequest(error)
                }
                crate::v2027_01::error::RequestFailure::ReadBody(error) => Self::ReadBody(error),
                crate::v2027_01::error::RequestFailure::DecodeResponse(error) => {
                    Self::DecodeResponse(error)
                }
                crate::v2027_01::error::RequestFailure::HttpStatus { status, body } => {
                    Self::HttpStatus { status, body }
                }
                crate::v2027_01::error::RequestFailure::UnexpectedStatus { status, body } => {
                    Self::UnexpectedStatus { status, body }
                }
                crate::v2027_01::error::RequestFailure::Timeout(error) => Self::Timeout(error),
            },
            eros::E8::B(error) => Self::PaymentError(error),
            eros::E8::C(error) => Self::PaymentNotReady(error),
            eros::E8::D(error) => Self::ResourceNotFound(error),
            eros::E8::E(error) => Self::OrderNotEligibleForRetry(error),
            eros::E8::F(error) => Self::PaymentAlreadyInProgress(error),
            eros::E8::G(error) => Self::ManualRetryLimitExceeded(error),
            eros::E8::H(error) => Self::HttpValidationError(error),
        }
    }
}
impl<T> CustomerPortalOrdersPayError<T> {
    pub(super) fn from_failure(error: crate::v2027_01::error::RequestFailure) -> Self {
        let union: eros::ErrorUnion<CustomerPortalOrdersPayErrors> = eros::ErrorUnion::new(error);
        union.into()
    }
}
/// Submit payment for asynchronous settlement.
///
/// A payment recovery token accepts only a replacement shared_payment_token_id
/// and returns the same limited fields as the recovery order lookup.
///
/// **Scopes**: `customer_portal:write` `payment_recovery`
pub struct CustomerPortalOrdersPay<'a, ClientService> {
    pub(super) client: &'a PolarClient<ClientService>,
    pub(super) id: crate::v2027_01::models::common::ids::OrderId,
    pub(super) payload: crate::v2027_01::models::orders::unions::CustomerOrderPay,
    pub(super) options: RequestOptions,
}
impl<'a, ClientService> CustomerPortalOrdersPay<'a, ClientService> {
    pub(crate) fn build_request(&self) -> Result<http::Request<RequestBody>, BuildRequestError> {
        let path = format!("v1/customer-portal/orders/{}/pay", self.id);
        let body = serde_json::to_vec(&self.payload)?;
        self.client.build_request(http::Method::PATCH, &path, Some(body.into()), &self.options)
    }

    pub fn options(mut self, options: RequestOptions) -> Self {
        self.options = options;
        self
    }
}
impl<'a, ClientService, Body> CustomerPortalOrdersPay<'a, ClientService>
where
    ClientService:
        tower::Service<http::Request<RequestBody>, Response = http::Response<Body>> + Clone,
    Body: http_body::Body<Data = bytes::Bytes>,
    Body::Error: Into<tower::BoxError>,
{
    async fn execute(
        self,
    ) -> Result<
        crate::v2027_01::models::orders::unions::CustomerPortalOrdersPayResponse202Union,
        CustomerPortalOrdersPayError<ClientService::Error>,
    > {
        let request = self.build_request().map_err(|error| {
            CustomerPortalOrdersPayError::from_failure(RequestFailure::BuildRequest(error))
        })?;
        let response =
            self.client.send(request).await.map_err(CustomerPortalOrdersPayError::Transport)?;
        let result: eros::Result<_, CustomerPortalOrdersPayErrors> = async {
            let response_code = response.status();
            let body_slice = response
                .into_body()
                .collect()
                .await
                .map_err(|error| eros::ErrorUnion::new(
                    RequestFailure::ReadBody(error.into()),
                ))?
                .to_bytes();
            match response_code {
                http::StatusCode::ACCEPTED => {
                    serde_json::from_slice::<
                        crate::v2027_01::models::orders::unions::CustomerPortalOrdersPayResponse202Union,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))
                }
                http::StatusCode::PAYMENT_REQUIRED => {
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::common::types::PaymentError,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::FORBIDDEN => {
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::common::types::PaymentNotReady,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::NOT_FOUND => {
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::common::types::ResourceNotFound,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::CONFLICT => {
                    #[derive(serde::Deserialize)]
                    #[serde(untagged)]
                    enum ResponseError {
                        Payload0(
                            crate::v2027_01::models::orders::types::OrderNotEligibleForRetry,
                        ),
                        Payload1(
                            crate::v2027_01::models::orders::types::PaymentAlreadyInProgress,
                        ),
                    }
                    let error = serde_json::from_slice::<ResponseError>(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(
                        match error {
                            ResponseError::Payload0(error) => {
                                eros::ErrorUnion::new(error)
                            }
                            ResponseError::Payload1(error) => {
                                eros::ErrorUnion::new(error)
                            }
                        },
                    )
                }
                http::StatusCode::UNPROCESSABLE_ENTITY => {
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::common::types::HttpValidationError,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::TOO_MANY_REQUESTS => {
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::orders::types::ManualRetryLimitExceeded,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(eros::ErrorUnion::new(error))
                }
                _ => {
                    Err(
                        eros::ErrorUnion::new(RequestFailure::UnexpectedStatus {
                            status: response_code,
                            body: body_slice,
                        }),
                    )
                }
            }
        }
            .await;
        result.map_err(Into::into)
    }

    pub async fn send(
        self,
    ) -> Result<
        crate::v2027_01::models::orders::unions::CustomerPortalOrdersPayResponse202Union,
        CustomerPortalOrdersPayError<ClientService::Error>,
    > {
        let duration = self.options.timeout.unwrap_or_else(|| self.client.default_timeout());
        tokio::time::timeout(duration, self.execute()).await.map_err(|error| {
            CustomerPortalOrdersPayError::from_failure(RequestFailure::Timeout(error))
        })?
    }
}
impl<'a, ClientService, Body> std::future::IntoFuture for CustomerPortalOrdersPay<'a, ClientService>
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
        crate::v2027_01::models::orders::unions::CustomerPortalOrdersPayResponse202Union,
        CustomerPortalOrdersPayError<ClientService::Error>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}
