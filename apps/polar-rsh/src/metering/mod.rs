//! The unified Polar client and its parts: the consumer-level layer
//! merchants call. One builder composes the offline Outpost client, the
//! event queue, and the Polar API fallback; the `Actor` helper binds a
//! customer identity to every call.
//!
//! A port of upstream's `src/metering/` and its `createPolar()` surface.

mod actor;
mod errors;
mod event;
mod polar;
mod queue;
mod queue_redis;

use std::sync::Arc;

pub use actor::{Actor, ActorBuilder, ActorInput, BenefitSelector, MeterSelector};
pub use errors::{DropReason, MeteringError};
pub use event::{
    CostMetadata, EventSchema, EventSchemas, LlmMetadata, SchemaIssue, parse_event_metadata,
    refused_indexes,
};
use http::Method;
pub use polar::{Environment, Polar, PolarBuilder, QueueChoice};
pub use queue::{MemoryEventQueue, QueueHooks};
pub use queue_redis::RedisEventQueue;
use serde::Deserialize;

use crate::outpost::{
    self, AccessToken, CustomerMeter, EventInput, GrantedBenefit, MeterQuery, Outpost,
    OutpostError, RequestBody,
};

/// The Polar API's answer to a customer-meters listing, as the fallback
/// when Outpost is not running.
#[derive(Debug, Deserialize)]
struct CustomerMetersPage {
    items: Vec<CustomerMeter>,
}

/// A benefit grant as the Polar API's benefit-grants listing carries it.
#[derive(Debug, Deserialize)]
struct BenefitGrant {
    benefit: GrantedBenefit,
    member_id: Option<String>,
    #[serde(default)]
    member: Option<GrantMember>,
    manually_revoked_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GrantMember {
    external_id: Option<String>,
}

/// The Polar API's answer to a benefit-grants listing, paginated.
#[derive(Debug, Deserialize)]
struct GrantsPage {
    items: Vec<BenefitGrant>,
    pagination: Pagination,
}

#[derive(Debug, Deserialize)]
struct Pagination {
    max_page: i64,
}

/// How many grants one fallback page carries.
const GRANTS_PAGE_SIZE: i64 = 100;

/// The composition layer: Outpost for local reads, the event queue for
/// delivery, and the Polar API for fallback reads — all riding the same
/// caller-supplied Tower transport.
pub struct MeteringClient<S> {
    outpost: Option<Outpost<S>>,
    fallback: FallbackTransport<S>,
    queue: MemoryEventQueue,
    hooks: QueueHooks,
    /// The schemas a config declares, by event name. An event the config
    /// declares validates against its schema before it goes anywhere.
    schemas: EventSchemas,
}

impl<S, B> MeteringClient<S>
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
    /// Starts the metering client with an Outpost instance for local reads
    /// and a memory queue for delivery. The `transport` carries the
    /// fallback reads to the Polar API when Outpost is out of reach.
    pub fn new(
        outpost: Option<Outpost<S>>,
        transport: S,
        base_url: url::Url,
        authorization: Option<http::HeaderValue>,
        polar_version: impl Into<String>,
    ) -> Self {
        Self {
            outpost,
            fallback: FallbackTransport {
                transport,
                base_url,
                authorization,
                polar_version: polar_version.into(),
            },
            queue: MemoryEventQueue::new(10_000, 100, std::time::Duration::from_secs(10)),
            hooks: QueueHooks { on_ack: Arc::new(|_| {}), on_rejected: Arc::new(|_, _| {}) },
            schemas: EventSchemas::new(),
        }
    }

    /// Declares the schemas the config validates event metadata against,
    /// by event name.
    pub fn with_schemas(mut self, schemas: EventSchemas) -> Self {
        self.schemas = schemas;
        self
    }

    /// Queues an event for delivery to Polar's ingestion endpoint and
    /// applies it to Outpost for local reduction. An event the config
    /// declares validates against its schema before it goes anywhere.
    ///
    /// # Errors
    /// Returns [`MeteringError::InvalidEvent`] when the metadata doesn't
    /// match the event's schema.
    pub async fn track(&self, event: EventInput) -> Result<(), MeteringError> {
        let event = parse_event_metadata(&self.schemas, &event)?;
        let event = EventInput {
            timestamp: Some(event.timestamp.unwrap_or_else(|| jiff::Timestamp::now().to_string())),
            external_id: Some(
                event.external_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            ),
            ..event
        };
        // Queue for delivery to Polar's ingestion endpoint.
        self.queue.enqueue(event.clone(), &self.hooks);
        // Apply locally through Outpost, best effort.
        if let Some(outpost) = &self.outpost {
            if let Err(error) = outpost.track(event).await {
                // An event the queue holds still delivers; the local
                // reduction catches up when the snapshot applies.
                let _ = error;
            }
        }
        Ok(())
    }

    /// Reads a customer's metered balance from Outpost when running,
    /// falling back to the Polar API (`GET /v1/customer-meters/`) when
    /// it's not or when it is out of reach.
    ///
    /// # Errors
    /// Returns the Outpost error when it was running and failed; the
    /// Polar API error when the fallback failed.
    pub async fn meter(&self, query: MeterQuery) -> Result<Option<CustomerMeter>, MeteringError> {
        // Outpost answers when it runs.
        if let Some(outpost) = &self.outpost {
            if outpost.connected() {
                match outpost.meter(query.clone()).await {
                    Ok(meter) => return Ok(meter),
                    // An unavailable Redis goes to the Polar API; the
                    // errors the harness knows surface to the merchant.
                    Err(OutpostError::RedisLost | OutpostError::RedisUnavailable) => {}
                    Err(error) => return Err(MeteringError::Outpost(error)),
                }
            }
        }
        // Outpost is not running or is out of reach: the Polar API answers.
        self.meter_fallback(&query).await
    }

    /// The benefit the customer holds, from Outpost when running, falling
    /// back to the Polar API (`GET /v1/benefit-grants/`) when it's not.
    ///
    /// # Errors
    /// Returns the Outpost error when it was running and failed; the
    /// Polar API error when the fallback failed.
    pub async fn benefit(
        &self,
        query: outpost::BenefitQuery,
    ) -> Result<Option<GrantedBenefit>, MeteringError> {
        // Outpost answers when it runs.
        if let Some(outpost) = &self.outpost {
            if outpost.connected() {
                match outpost.benefit(query.clone()).await {
                    Ok(benefit) => return Ok(benefit),
                    Err(OutpostError::RedisLost | OutpostError::RedisUnavailable) => {}
                    Err(error) => return Err(MeteringError::Outpost(error)),
                }
            }
        }
        // Outpost is not running or is out of reach: the Polar API answers.
        self.benefit_fallback(&query).await
    }

    /// Waits for the queue to deliver every event it holds.
    ///
    /// # Errors
    /// Returns a timeout error when the deadline passes with events
    /// still queued.
    pub async fn flush(&self, timeout: std::time::Duration) -> Result<(), MeteringError> {
        let deadline = tokio::time::Instant::now() + timeout;
        while !self.queue.is_empty() && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        if self.queue.is_empty() { Ok(()) } else { Err(MeteringError::DeliveryTimeout(Vec::new())) }
    }

    /// Fetches a customer's snapshot ahead of the first read, so it
    /// doesn't wait the 5-second timeout.
    pub async fn warmup(&self, customer_id: Option<&str>, external_customer_id: Option<&str>) {
        if let Some(outpost) = &self.outpost {
            if outpost.connected() {
                let _ = outpost
                    .actor(customer_id.map(str::to_owned), external_customer_id.map(str::to_owned))
                    .await;
            }
        }
    }

    /// Closes the Outpost instance and the queue after delivery.
    pub async fn close(&mut self) {
        self.queue.close();
        if let Some(outpost) = &mut self.outpost {
            outpost.close().await;
        }
    }

    /// The Polar API's read of the customer's metered balance: a listing
    /// with `limit: 1`, the first item.
    async fn meter_fallback(
        &self,
        query: &MeterQuery,
    ) -> Result<Option<CustomerMeter>, MeteringError> {
        let mut pairs: Vec<(&str, &str)> = Vec::new();
        if let Some(meter_id) = &query.meter_id {
            pairs.push(("meter_id", meter_id.as_str()));
        }
        if let Some(external_meter_id) = &query.external_meter_id {
            pairs.push(("external_meter_id", external_meter_id.as_str()));
        }
        if let Some(customer_id) = &query.customer_id {
            pairs.push(("customer_id", customer_id.as_str()));
        }
        if let Some(external_customer_id) = &query.external_customer_id {
            pairs.push(("external_customer_id", external_customer_id.as_str()));
        }
        pairs.push(("limit", "1"));
        let page: CustomerMetersPage = self.fallback.get("/v1/customer-meters/", &pairs).await?;
        Ok(page.items.into_iter().next())
    }

    /// The Polar API's read of the customer's granted benefits: a listing
    /// of the grants the customer holds, filtered to the one the query
    /// names.
    async fn benefit_fallback(
        &self,
        query: &outpost::BenefitQuery,
    ) -> Result<Option<GrantedBenefit>, MeteringError> {
        let customer: Vec<(String, String)> = if let Some(customer_id) = &query.customer_id {
            vec![("customer_id".into(), customer_id.clone())]
        } else {
            vec![(
                "external_customer_id".into(),
                query.external_customer_id.clone().unwrap_or_default(),
            )]
        };
        let mut page = 1;
        loop {
            let mut pairs = customer.clone();
            if let Some(benefit_id) = &query.benefit_id {
                pairs.push(("benefit_id".into(), benefit_id.clone()));
            }
            if let Some(external_benefit_id) = &query.external_benefit_id {
                pairs.push(("external_benefit_id".into(), external_benefit_id.clone()));
            }
            pairs.push(("is_granted".into(), "true".into()));
            pairs.push(("limit".into(), GRANTS_PAGE_SIZE.to_string()));
            if page > 1 {
                pairs.push(("page".into(), page.to_string()));
            }
            let owned: Vec<(&str, &str)> =
                pairs.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
            let grants: GrantsPage = self.fallback.get("/v1/benefit-grants/", &owned).await?;
            let held = grants.items.iter().find(|grant| {
                grant.manually_revoked_at.is_none()
                    && (grant.member_id.is_none()
                        || query.member_id.as_deref() == grant.member_id.as_deref()
                        || query.external_member_id.as_deref().is_some_and(|external| {
                            grant
                                .member
                                .as_ref()
                                .is_some_and(|m| m.external_id.as_deref() == Some(external))
                        }))
            });
            if let Some(held) = held {
                return Ok(Some(held.benefit.clone()));
            }
            if page >= grants.pagination.max_page {
                return Ok(None);
            }
            page += 1;
        }
    }
}

/// The fallback transport: a Tower service pointed at the Polar API's
/// routes, carrying the version and authentication the caller names.
pub struct FallbackTransport<S> {
    transport: S,
    base_url: url::Url,
    authorization: Option<http::HeaderValue>,
    polar_version: String,
}

impl<S, B> FallbackTransport<S>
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
    /// One JSON GET to the Polar API through the transport, carrying the
    /// version and authentication the fallback rides.
    pub(crate) async fn get<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, &str)],
    ) -> Result<T, MeteringError> {
        let mut url = self.base_url.clone();
        url.set_path(path);
        for (key, value) in query {
            url.query_pairs_mut().append_pair(key, value);
        }
        let mut builder = http::Request::builder()
            .uri(url.as_str())
            .method(Method::GET)
            .header("Accept", "application/json")
            .header("Polar-Version", &self.polar_version);
        if let Some(authorization) = &self.authorization {
            builder = builder.header(http::header::AUTHORIZATION, authorization.clone());
        }
        let request = builder
            .body(RequestBody::default())
            .map_err(|error| MeteringError::Polar(error.to_string()))?;
        use tower::ServiceExt;
        let response = self
            .transport
            .clone()
            .oneshot(request)
            .await
            .map_err(|error| MeteringError::Polar(error.to_string()))?;
        use http_body_util::BodyExt;
        let body = response
            .into_body()
            .collect()
            .await
            .map_err(|error| MeteringError::Polar(error.to_string()))?
            .to_bytes();
        serde_json::from_slice(&body).map_err(|error| MeteringError::Polar(error.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_display_messages_match() {
        assert_eq!(
            MeteringError::UnknownMeter("my_meter".into()).to_string(),
            "No meter found matching my_meter"
        );
    }
}
