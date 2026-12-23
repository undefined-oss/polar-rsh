use http_body_util::BodyExt;

use crate::v2027_01::{
    client::{PolarClient, RequestBody, RequestOptions},
    error::{BuildRequestError, RequestFailure},
};
#[derive(Debug, thiserror::Error)]
pub enum OrganizationDomainsVerifyError<TransportError> {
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
    /// The DNS TXT record was not found.
    #[error("{message}: {0}", message = "The DNS TXT record was not found.")]
    OrganizationDomainVerificationFailed(
        #[source]
        crate::v2027_01::models::organization_domains::types::OrganizationDomainVerificationFailed,
    ),
    /// You don't have the permission to manage the organization.
    #[error(
        "{message}: {0}",
        message = "You don't have the permission to manage the organization."
    )]
    NotPermitted(#[source] crate::v2027_01::models::common::types::NotPermitted),
    /// Organization or domain not found.
    #[error("{message}: {0}", message = "Organization or domain not found.")]
    ResourceNotFound(#[source] crate::v2027_01::models::common::types::ResourceNotFound),
    /// Another organization already verified the domain.
    #[error("{message}: {0}", message = "Another organization already verified the domain.")]
    OrganizationDomainVerifiedElsewhere(
        #[source]
        crate::v2027_01::models::organization_domains::types::OrganizationDomainVerifiedElsewhere,
    ),
    /// Validation Error
    #[error("{message}: {0}", message = "Validation Error")]
    HttpValidationError(#[source] crate::v2027_01::models::common::types::HttpValidationError),
}
pub(super) type OrganizationDomainsVerifyErrors = (
    crate::v2027_01::error::RequestFailure,
    crate::v2027_01::models::organization_domains::types::OrganizationDomainVerificationFailed,
    crate::v2027_01::models::common::types::NotPermitted,
    crate::v2027_01::models::common::types::ResourceNotFound,
    crate::v2027_01::models::organization_domains::types::OrganizationDomainVerifiedElsewhere,
    crate::v2027_01::models::common::types::HttpValidationError,
);
impl<T> From<eros::ErrorUnion<OrganizationDomainsVerifyErrors>>
    for OrganizationDomainsVerifyError<T>
{
    fn from(error: eros::ErrorUnion<OrganizationDomainsVerifyErrors>) -> Self {
        match error.into_enum() {
            eros::E6::A(error) => match error {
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
            eros::E6::B(error) => Self::OrganizationDomainVerificationFailed(error),
            eros::E6::C(error) => Self::NotPermitted(error),
            eros::E6::D(error) => Self::ResourceNotFound(error),
            eros::E6::E(error) => Self::OrganizationDomainVerifiedElsewhere(error),
            eros::E6::F(error) => Self::HttpValidationError(error),
        }
    }
}
impl<T> OrganizationDomainsVerifyError<T> {
    pub(super) fn from_failure(error: crate::v2027_01::error::RequestFailure) -> Self {
        let union: eros::ErrorUnion<OrganizationDomainsVerifyErrors> = eros::ErrorUnion::new(error);
        union.into()
    }
}
/// Verify a domain by looking up its DNS TXT record.
///
/// Adds the domain and its subdomains to the embed hosts. Once the organization
/// can take payments, Apple Pay and Google Pay work on them. DNS changes can
/// take a few minutes to propagate: retry on a 400. Verifying a verified domain
/// returns it unchanged.
///
/// **Scopes**: `organizations:write`
///
/// **Token subjects**: `Organization` `Platform` `User`
///
/// **Attributes**: open-world
pub struct OrganizationDomainsVerify<'a, ClientService> {
    pub(super) client: &'a PolarClient<ClientService>,
    pub(super) id: crate::v2027_01::models::common::ids::OrganizationId,
    pub(super) domain_id: crate::v2027_01::models::common::ids::DomainId,
    pub(super) options: RequestOptions,
}
impl<'a, ClientService> OrganizationDomainsVerify<'a, ClientService> {
    pub(crate) fn build_request(&self) -> Result<http::Request<RequestBody>, BuildRequestError> {
        let path = format!("v1/organizations/{}/domains/{}/verify", self.id, self.domain_id);
        self.client.build_request(http::Method::POST, &path, None, &self.options)
    }

    pub fn options(mut self, options: RequestOptions) -> Self {
        self.options = options;
        self
    }
}
impl<'a, ClientService, Body> OrganizationDomainsVerify<'a, ClientService>
where
    ClientService:
        tower::Service<http::Request<RequestBody>, Response = http::Response<Body>> + Clone,
    Body: http_body::Body<Data = bytes::Bytes>,
    Body::Error: Into<tower::BoxError>,
{
    async fn execute(
        self,
    ) -> Result<
        crate::v2027_01::models::organization_domains::types::OrganizationDomain,
        OrganizationDomainsVerifyError<ClientService::Error>,
    > {
        let request = self.build_request().map_err(|error| {
            OrganizationDomainsVerifyError::from_failure(RequestFailure::BuildRequest(error))
        })?;
        let response =
            self.client.send(request).await.map_err(OrganizationDomainsVerifyError::Transport)?;
        let result: eros::Result<_, OrganizationDomainsVerifyErrors> = async {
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
                http::StatusCode::OK => {
                    serde_json::from_slice::<
                        crate::v2027_01::models::organization_domains::types::OrganizationDomain,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))
                }
                http::StatusCode::BAD_REQUEST => {
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::organization_domains::types::OrganizationDomainVerificationFailed,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(eros::ErrorUnion::new(error))
                }
                http::StatusCode::FORBIDDEN => {
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::common::types::NotPermitted,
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
                    let error = serde_json::from_slice::<
                        crate::v2027_01::models::organization_domains::types::OrganizationDomainVerifiedElsewhere,
                    >(&body_slice)
                        .map_err(|error| eros::ErrorUnion::new(
                            RequestFailure::DecodeResponse(error),
                        ))?;
                    Err(eros::ErrorUnion::new(error))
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
        crate::v2027_01::models::organization_domains::types::OrganizationDomain,
        OrganizationDomainsVerifyError<ClientService::Error>,
    > {
        let duration = self.options.timeout.unwrap_or_else(|| self.client.default_timeout());
        tokio::time::timeout(duration, self.execute()).await.map_err(|error| {
            OrganizationDomainsVerifyError::from_failure(RequestFailure::Timeout(error))
        })?
    }
}
impl<'a, ClientService, Body> std::future::IntoFuture
    for OrganizationDomainsVerify<'a, ClientService>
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
        crate::v2027_01::models::organization_domains::types::OrganizationDomain,
        OrganizationDomainsVerifyError<ClientService::Error>,
    >;

    fn into_future(self) -> Self::IntoFuture {
        Box::pin(self.send())
    }
}
