//! The OpenTelemetry reporting upstream calls telemetry: spans and metrics
//! reduced to OTLP protobuf bytes this instance holds until it hands them
//! to the shared Redis, from where the pulling instance relays them to
//! Polar. A port of upstream's `telemetry.py` and `telemetry.ts`.
//!
//! Not merchant observability: the providers wire to the module's own
//! buffer exporters, the buffer goes to the shared store, and the store
//! goes to Polar — the environment variable
//! [`TELEMETRY_ENV`](super::TELEMETRY_ENV) turns the whole path off.

use std::sync::{Arc, Mutex};

use opentelemetry::{
    KeyValue,
    trace::{Status, TraceId},
};
use opentelemetry_proto::{
    tonic::collector::{
        metrics::v1::ExportMetricsServiceRequest, trace::v1::ExportTraceServiceRequest,
    },
    transform::{common::tonic::ResourceAttributesWithSchema, trace::tonic as trace_tonic},
};
use opentelemetry_sdk::{
    Resource,
    error::OTelSdkResult,
    metrics::{
        PeriodicReader, SdkMeterProvider, Temporality, data::ResourceMetrics,
        exporter::PushMetricExporter,
    },
    trace::{BatchSpanProcessor, SdkTracerProvider, SpanData, SpanExporter},
};
use prost::Message;

use super::{REPORT_INTERVAL, SPAN_SAMPLE_RATE, TELEMETRY_ENV, shared::leaf};

/// Set on the spans the trace-id sampling keeps: each stands for this many
/// spans without an error or a drift.
pub(super) const SAMPLE_RATE_ATTRIBUTE: &str = "outpost.sample_rate";
/// Marks a span whose snapshot saw a local value Polar's does not carry:
/// the drifts matter more than the healthy flow.
pub(super) const SNAPSHOT_DELTA_ATTRIBUTE: &str = "outpost.snapshot.delta";

/// Whether the environment left OpenTelemetry reporting on: upstream
/// defaults it on, and only `0` turns it off.
pub(super) fn is_telemetry_enabled() -> bool {
    !matches!(std::env::var(TELEMETRY_ENV).as_deref(), Ok("0"))
}

/// Whether the trace-id sampling keeps the span: a fraction of the healthy
/// flow represents it, the errors and the drifts all stand for themselves.
pub(super) fn is_sampled(trace_id: TraceId) -> bool {
    (u128::from_be_bytes(trace_id.to_bytes()) & 0xFFFF_FFFF) % SPAN_SAMPLE_RATE == 0
}

/// The serialized exports an instance holds until it hands them to the
/// shared Redis. The exporters fill it from their own threads.
#[derive(Debug, Default)]
pub(super) struct TelemetryBuffer {
    exports: Mutex<(Vec<Vec<u8>>, Vec<Vec<u8>>)>,
}

impl TelemetryBuffer {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn add_spans(&self, body: Vec<u8>) {
        leaf(self.exports.lock()).0.push(body);
    }

    pub(super) fn add_metrics(&self, body: Vec<u8>) {
        leaf(self.exports.lock()).1.push(body);
    }

    /// Takes every export the instance holds.
    pub(super) fn take(&self) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        std::mem::take(&mut *leaf(self.exports.lock()))
    }

    /// Exports the shared Redis did not take wait for the next flush, the
    /// newest at most.
    pub(super) fn put_back(&self, mut spans: Vec<Vec<u8>>, mut metrics: Vec<Vec<u8>>, cap: usize) {
        let mut exports = leaf(self.exports.lock());
        spans.append(&mut exports.0);
        exports.0 = spans.split_off(spans.len().saturating_sub(cap));
        metrics.append(&mut exports.1);
        exports.1 = metrics.split_off(metrics.len().saturating_sub(cap));
    }
}

/// A span's export keeps: what the sampling marked, what failed, and what
/// saw a value Polar's snapshot does not carry.
fn kept(span: &SpanData) -> bool {
    span.attributes.iter().any(|attribute| attribute.key.as_str() == SAMPLE_RATE_ATTRIBUTE)
        || matches!(span.status, Status::Error { .. })
        || span.attributes.iter().any(|attribute| {
            attribute.key.as_str() == SNAPSHOT_DELTA_ATTRIBUTE
                && attribute.value == opentelemetry::Value::Bool(true)
        })
}

/// Serializes the kept spans of a batch into one OTLP export request.
#[derive(Debug)]
pub(super) struct BufferSpanExporter {
    buffer: Arc<TelemetryBuffer>,
    resource: ResourceAttributesWithSchema,
}

impl SpanExporter for BufferSpanExporter {
    fn export(&self, batch: Vec<SpanData>) -> impl Future<Output = OTelSdkResult> + Send {
        let kept: Vec<SpanData> = batch.into_iter().filter(|span| kept(span)).collect();
        if !kept.is_empty() {
            let request = ExportTraceServiceRequest {
                resource_spans: trace_tonic::group_spans_by_resource_and_scope(
                    kept,
                    &self.resource,
                ),
            };
            self.buffer.add_spans(request.encode_to_vec());
        }
        std::future::ready(Ok(()))
    }
}

/// Serializes each metrics collection into one OTLP export request.
#[derive(Debug)]
pub(super) struct BufferMetricExporter {
    buffer: Arc<TelemetryBuffer>,
}

impl PushMetricExporter for BufferMetricExporter {
    fn export(&self, metrics: &ResourceMetrics) -> impl Future<Output = OTelSdkResult> + Send {
        self.buffer.add_metrics(ExportMetricsServiceRequest::from(metrics).encode_to_vec());
        std::future::ready(Ok(()))
    }

    fn force_flush(&self) -> OTelSdkResult {
        Ok(())
    }

    fn shutdown_with_timeout(&self, _timeout: std::time::Duration) -> OTelSdkResult {
        Ok(())
    }

    fn temporality(&self) -> Temporality {
        Temporality::Delta
    }
}

/// What every export carries: the SDK's own name, this crate's version, and
/// the language of the client reporting.
fn resource() -> Resource {
    Resource::builder()
        .with_attributes([
            KeyValue::new("service.name", "outpost"),
            KeyValue::new("service.version", env!("CARGO_PKG_VERSION")),
            KeyValue::new("telemetry.sdk.language", "rust"),
        ])
        .build()
}

/// The tracing side: spans batch in the background, the exporter keeps the
/// few that matter, and the buffer holds them for the shared Redis.
pub(super) fn create_tracer_provider(buffer: Arc<TelemetryBuffer>) -> SdkTracerProvider {
    let resource = resource();
    SdkTracerProvider::builder()
        .with_resource(resource.clone())
        .with_span_processor(
            BatchSpanProcessor::builder(BufferSpanExporter {
                buffer,
                resource: ResourceAttributesWithSchema::from(&resource),
            })
            .build(),
        )
        .build()
}

/// The metrics side: collected on an interval, the exporter serializes each
/// collection, and the buffer holds it for the shared Redis.
pub(super) fn create_meter_provider(buffer: Arc<TelemetryBuffer>) -> SdkMeterProvider {
    let reader = PeriodicReader::builder(BufferMetricExporter { buffer })
        .with_interval(std::time::Duration::from_secs(REPORT_INTERVAL))
        .build();
    SdkMeterProvider::builder().with_resource(resource()).with_reader(reader).build()
}

#[cfg(test)]
mod tests {
    use opentelemetry::trace::{Span as _, Tracer, TracerProvider as _};

    use super::*;

    #[test]
    fn the_sampling_keeps_a_fraction_of_trace_ids() {
        // Any id whose low 32 bits divide by the rate.
        assert!(is_sampled(TraceId::from(10_u128)));
        assert!(!is_sampled(TraceId::from(11_u128)));
    }

    #[test]
    fn the_buffer_keeps_the_newest_exports_a_flush_could_not_push() {
        let buffer = TelemetryBuffer::new();
        for i in 0..5 {
            buffer.add_spans(vec![i]);
        }
        let (spans, metrics) = buffer.take();
        assert_eq!(spans.len(), 5);
        assert!(metrics.is_empty());
        buffer.put_back(spans, metrics, 3);
        let (spans, _) = buffer.take();
        assert_eq!(spans, vec![vec![2], vec![3], vec![4]]);
    }

    #[test]
    fn the_span_exporter_round_trips_a_kept_span_through_otlp() {
        let buffer = Arc::new(TelemetryBuffer::new());
        let provider = create_tracer_provider(buffer.clone());
        let tracer = provider.tracer("outpost");
        let mut span = tracer.build(tracer.span_builder("outpost.redis.connect"));
        span.set_attribute(KeyValue::new(SAMPLE_RATE_ATTRIBUTE, SPAN_SAMPLE_RATE as i64));
        span.end();
        provider.force_flush().expect("the provider flushes");

        let (spans, _) = buffer.take();
        assert_eq!(spans.len(), 1, "the kept span exports");
        let request = ExportTraceServiceRequest::decode(spans[0].as_slice())
            .expect("the export decodes as OTLP");
        let names: Vec<&str> = request
            .resource_spans
            .iter()
            .flat_map(|resource| resource.scope_spans.iter())
            .flat_map(|scope| scope.spans.iter())
            .map(|span| span.name.as_str())
            .collect();
        assert_eq!(names, vec!["outpost.redis.connect"]);
        let _ = provider.shutdown();
    }
}
