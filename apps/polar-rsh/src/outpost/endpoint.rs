//! The plumbing every Outpost HTTP route rides: a caller-supplied Tower
//! transport, the endpoint, the credential, and the default request
//! deadline.

use std::time::Duration;

use http::{Method, StatusCode};
use http_body_util::BodyExt;
use tower::ServiceExt;
use url::Url;

use super::{RequestBody, errors::OutpostError};

fn retry_after(text: &str) -> Option<f64> {
    text.trim().parse::<f64>().ok().filter(|delay| *delay >= 0.0)
}

/// Requests carry the headers the generated Polar clients send, including
/// the `Polar-Version` Outpost names —
/// [`POLAR_VERSION`](super::token::POLAR_VERSION) unless the builder
/// overrode it.
pub(super) struct PolarEndpoint<S> {
    pub(super) service: S,
    pub(super) base_url: Url,
    pub(super) authorization: Option<http::HeaderValue>,
    pub(super) polar_version: String,
    pub(super) timeout: Duration,
}

impl<S> PolarEndpoint<S> {
    /// Build a request: relative paths join with the base URL's path as a
    /// directory, JSON bodies carry the content type, and Outpost names its
    /// API version.
    pub(super) fn build(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
    ) -> Result<http::Request<RequestBody>, OutpostError> {
        let mut base_url = self.base_url.clone();
        if !base_url.path().ends_with('/') {
            base_url.set_path(&format!("{}/", base_url.path()));
        }
        let base_url =
            base_url.join("./").map_err(|error| OutpostError::BuildRequest(error.to_string()))?;
        let mut request = http::Request::builder()
            .uri(format!("{base_url}{path}").as_str())
            .method(method)
            .header("Accept", "application/json")
            .header("Polar-Version", self.polar_version.as_str());
        if let Some(authorization) = &self.authorization {
            request = request.header(http::header::AUTHORIZATION, authorization.clone());
        }
        if body.is_some() {
            request = request.header(http::header::CONTENT_TYPE, "application/json");
        }
        request
            .body(RequestBody::new(body.map(bytes::Bytes::from).unwrap_or_default()))
            .map_err(|error| OutpostError::BuildRequest(error.to_string()))
    }
}

impl<S, B> PolarEndpoint<S>
where
    S: tower::Service<http::Request<RequestBody>, Response = http::Response<B>>
        + Clone
        + Send
        + Sync
        + 'static,
    S::Future: Send,
    S::Error: std::error::Error + Send + Sync + 'static,
    B: http_body::Body<Data = bytes::Bytes> + Send + 'static,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    /// One request through the transport, decoding the answer. The lost link
    /// plays upstream's transport errors; a refused credential stops the
    /// instance.
    pub(super) async fn request<T: serde::de::DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: Option<Vec<u8>>,
        timeout: Option<Duration>,
    ) -> Result<T, OutpostError> {
        let request = self.build(method, path, body)?;
        let deadline = timeout.unwrap_or(self.timeout);
        let future = async {
            let response = self
                .service
                .clone()
                .oneshot(request)
                .await
                .map_err(|error| OutpostError::Http(error.to_string()))?;
            let status = response.status();
            let retry_after = response
                .headers()
                .get("Retry-After")
                .and_then(|value| value.to_str().ok())
                .and_then(retry_after);
            let body = response
                .into_body()
                .collect()
                .await
                .map_err(|error| OutpostError::Http(error.to_string()))?
                .to_bytes();
            if status == StatusCode::UNAUTHORIZED || status == StatusCode::FORBIDDEN {
                return Err(OutpostError::Refused);
            }
            if !status.is_success() {
                return Err(OutpostError::Status { status: status.as_u16(), retry_after });
            }
            serde_json::from_slice(&body)
                .map_err(|error| OutpostError::DecodeResponse(error.to_string()))
        };
        tokio::time::timeout(deadline, future).await.map_err(|_| OutpostError::Timeout)?
    }

    /// One raw request through the transport: the relay concatenates
    /// serialized OTLP protobuf messages, sends them as one body, and only
    /// the status code decides whether the batch lands or waits. Only the
    /// forwarding headers ride — the merchant's credential, and the
    /// organization this instance runs.
    pub(super) async fn send_protobuf(
        &self,
        path: &str,
        body: bytes::Bytes,
    ) -> Result<u16, OutpostError> {
        let request = self.build(http::Method::POST, path, Some(body.to_vec()))?;
        let mut request = request;
        // The relay's bodies are protobuf, not JSON.
        request.headers_mut().insert(
            http::header::CONTENT_TYPE,
            http::HeaderValue::from_static("application/x-protobuf"),
        );
        let future = async {
            let response = self
                .service
                .clone()
                .oneshot(request)
                .await
                .map_err(|error| OutpostError::Http(error.to_string()))?;
            Ok(response.status().as_u16())
        };
        tokio::time::timeout(self.timeout, future).await.map_err(|_| OutpostError::Timeout)?
    }
}
