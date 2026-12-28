//! A ready-made Tower transport over [`reqwest`], for merchants who do not
//! bring their own HTTP client.
//!
//! `ReqwestTransport` adapts a `reqwest` client to the `tower::Service`
//! shape the generated Polar client sends through. Build one with
//! [`ReqwestTransport::new`] for plain HTTP — the conformance harness and
//! local Polar servers — or supply a TLS-configured client through
//! [`ReqwestTransport::with_client`] for `https://api.polar.sh`.

use std::{
    future::Future,
    pin::Pin,
    task::{Context, Poll},
};

use bytes::Bytes;
use http_body_util::BodyExt;

/// Body type the transports this client rides accept: the same shape the
/// generated polar-rsh client sends.
pub type RequestBody = http_body_util::Full<Bytes>;

/// A Tower service forwarding requests through a `reqwest` client.
///
/// Requests execute as-is, one per call; the client owns connection pooling
/// and HTTP/1.1 keep-alive. Cloning shares the client.
#[derive(Clone, Debug)]
pub struct ReqwestTransport {
    client: reqwest::Client,
}

impl ReqwestTransport {
    /// A transport over a plain-HTTP `reqwest` client.
    ///
    /// # Errors
    /// Returns reqwest's error if the client cannot be built.
    pub fn new() -> reqwest::Result<Self> {
        Ok(Self { client: reqwest::Client::builder().build()? })
    }

    /// A transport over a caller-configured client, TLS included.
    pub fn with_client(client: reqwest::Client) -> Self {
        Self { client }
    }
}

impl Default for ReqwestTransport {
    fn default() -> Self {
        Self::new().expect("the default reqwest client builds")
    }
}

impl tower::Service<http::Request<RequestBody>> for ReqwestTransport {
    type Error = reqwest::Error;
    type Future =
        Pin<Box<dyn Future<Output = Result<Self::Response, Self::Error>> + Send + 'static>>;
    type Response = http::Response<reqwest::Body>;

    fn poll_ready(&mut self, _cx: &mut Context<'_>) -> Poll<Result<(), Self::Error>> {
        Poll::Ready(Ok(()))
    }

    fn call(&mut self, request: http::Request<RequestBody>) -> Self::Future {
        let client = self.client.clone();
        Box::pin(async move {
            let (parts, body) = request.into_parts();
            // A `Full` body never errors; it only buffers the request's bytes.
            let bytes: Bytes = body.collect().await.expect("a Full body is infallible").to_bytes();
            let request = reqwest::Request::try_from(http::Request::from_parts(parts, bytes))?;
            let response = client.execute(request).await?;
            Ok(response.into())
        })
    }
}
