//! The OpenTelemetry reporting upstream calls telemetry: spans and metrics
//! reduced to OTLP protobuf bytes this instance holds until it hands them
//! to the shared Redis, from where the pulling instance relays them to
//! Polar. A port of upstream's `telemetry.py` and `telemetry.ts`.
//!
//! Not merchant observability: the providers wire to the module's own
//! buffer exporters, the buffer goes to the shared store, and the store
//! goes to Polar — the environment variable
//! [`TELEMETRY_ENV`](super::TELEMETRY_ENV) turns the whole path off.
//!
//! Without the `outpost-telemetry` feature the whole file is the same API
//! surface compiled inert: the client's hooks read identically, and
//! nothing measures.

#[cfg(feature = "usage-tracking-telemetry")]
mod reporting {

    use std::{
        sync::{Arc, Mutex},
        time::Instant,
    };

    use opentelemetry::{
        KeyValue,
        metrics::{Counter, Gauge, Histogram, MeterProvider as _},
        trace::{Span as _, Status, TraceId, Tracer as _, TracerProvider as _},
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
            Aggregation, Instrument, PeriodicReader, SdkMeterProvider, Stream, Temporality,
            data::ResourceMetrics, exporter::PushMetricExporter,
        },
        trace::{BatchSpanProcessor, SdkTracer, SdkTracerProvider, SpanData, SpanExporter},
    };
    use prost::Message;

    use crate::outpost::{
        REPORT_INTERVAL, SPAN_SAMPLE_RATE, TELEMETRY_ENV, errors::OutpostError, shared::leaf,
    };

    /// Set on the spans the trace-id sampling keeps: each stands for this many
    /// spans without an error or a drift.
    pub(crate) const SAMPLE_RATE_ATTRIBUTE: &str = "outpost.sample_rate";
    /// Marks a span whose snapshot saw a local value Polar's does not carry:
    /// the drifts matter more than the healthy flow.
    pub(crate) const SNAPSHOT_DELTA_ATTRIBUTE: &str = "outpost.snapshot.delta";

    /// Whether the environment left OpenTelemetry reporting on: upstream
    /// defaults it on, and only `0` turns it off.
    pub(crate) fn is_telemetry_enabled() -> bool {
        !matches!(std::env::var(TELEMETRY_ENV).as_deref(), Ok("0"))
    }

    /// Whether the trace-id sampling keeps the span: a fraction of the healthy
    /// flow represents it, the errors and the drifts all stand for themselves.
    pub(crate) fn is_sampled(trace_id: TraceId) -> bool {
        (u128::from_be_bytes(trace_id.to_bytes()) & 0xFFFF_FFFF) % SPAN_SAMPLE_RATE == 0
    }

    /// The serialized exports an instance holds until it hands them to the
    /// shared Redis. The exporters fill it from their own threads.
    #[derive(Debug, Default)]
    pub(crate) struct TelemetryBuffer {
        exports: Mutex<Exports>,
    }

    /// The buffer's spans and metrics, serialized as OTLP protobuf bytes.
    type Exports = (Vec<Vec<u8>>, Vec<Vec<u8>>);

    impl TelemetryBuffer {
        pub(crate) fn new() -> Self {
            Self::default()
        }

        pub(crate) fn add_spans(&self, body: Vec<u8>) {
            leaf(self.exports.lock()).0.push(body);
        }

        pub(crate) fn add_metrics(&self, body: Vec<u8>) {
            leaf(self.exports.lock()).1.push(body);
        }

        /// Takes every export the instance holds.
        pub(crate) fn take(&self) -> Exports {
            std::mem::take(&mut *leaf(self.exports.lock()))
        }

        /// Exports the shared Redis did not take wait for the next flush, the
        /// newest at most.
        pub(crate) fn put_back(
            &self,
            mut spans: Vec<Vec<u8>>,
            mut metrics: Vec<Vec<u8>>,
            cap: usize,
        ) {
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
    pub(crate) struct BufferSpanExporter {
        buffer: Arc<TelemetryBuffer>,
        resource: ResourceAttributesWithSchema,
    }

    impl SpanExporter for BufferSpanExporter {
        fn export(&self, batch: Vec<SpanData>) -> impl Future<Output = OTelSdkResult> + Send {
            let kept: Vec<SpanData> = batch.into_iter().filter(kept).collect();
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
    pub(crate) struct BufferMetricExporter {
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
    pub(crate) fn create_tracer_provider(buffer: Arc<TelemetryBuffer>) -> SdkTracerProvider {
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
    /// collection, and the buffer holds it for the shared Redis. The two
    /// duration instruments aggregate as exponential histograms, as upstream's
    /// views prescribe.
    pub(crate) fn create_meter_provider(buffer: Arc<TelemetryBuffer>) -> SdkMeterProvider {
        let reader = PeriodicReader::builder(BufferMetricExporter { buffer })
            .with_interval(std::time::Duration::from_secs(REPORT_INTERVAL))
            .build();
        let exponential = |name: &'static str| {
            move |instrument: &Instrument| {
                (instrument.name() == name).then(|| {
                    Stream::builder()
                        .with_name(name)
                        .with_aggregation(Aggregation::Base2ExponentialHistogram {
                            max_size: 160,
                            max_scale: 20,
                            record_min_max: true,
                        })
                        .build()
                        .expect("the duration view is valid")
                })
            }
        };
        SdkMeterProvider::builder()
            .with_resource(resource())
            .with_reader(reader)
            .with_view(exponential("outpost.ingest.duration"))
            .with_view(exponential("outpost.read.duration"))
            .build()
    }

    /// The instruments an enabled instance records.
    struct Instruments {
        ingest_duration: Histogram<f64>,
        ingest_buckets: Counter<u64>,
        read_duration: Histogram<f64>,
        redis_memory: Gauge<u64>,
        redis_keys: Gauge<u64>,
    }

    /// The reporting an instance carries: the tracer its spans ride, the
    /// instruments its operations record, and the providers close shuts down.
    /// Constructed inert; [`Telemetry::start`] lights it up when the
    /// environment left it on. The state sits behind a lock so the shared
    /// client, held in an `Arc`, can start and stop it without a mutable
    /// borrow.
    pub(crate) struct Telemetry {
        state: std::sync::RwLock<TelemetryState>,
    }

    struct TelemetryState {
        enabled: bool,
        tracer: Option<SdkTracer>,
        connection_id: Option<String>,
        instruments: Option<Instruments>,
        buffer: Option<Arc<TelemetryBuffer>>,
        tracer_provider: Option<SdkTracerProvider>,
        meter_provider: Option<SdkMeterProvider>,
    }

    impl Default for Telemetry {
        fn default() -> Self {
            Self {
                state: std::sync::RwLock::new(TelemetryState {
                    enabled: false,
                    tracer: None,
                    connection_id: None,
                    instruments: None,
                    buffer: None,
                    tracer_provider: None,
                    meter_provider: None,
                }),
            }
        }
    }

    impl Telemetry {
        /// Whether the environment left OpenTelemetry reporting on.
        pub(crate) fn is_enabled(&self) -> bool {
            self.state.read().expect("unpoisoned").enabled
        }

        /// Takes the buffer the shared Redis later receives this instance's
        /// exports from, so the push owns it exclusively.
        pub(crate) fn take_buffer(&self) -> Option<Arc<TelemetryBuffer>> {
            self.state.read().expect("unpoisoned").buffer.clone()
        }

        /// Lights the reporting up, as upstream's `__aenter__` does: fresh
        /// providers over one buffer, the instruments, and a connection id the
        /// spans carry.
        pub(crate) fn start(&self) {
            if !is_telemetry_enabled() {
                return;
            }
            let buffer = Arc::new(TelemetryBuffer::new());
            let tracer_provider = create_tracer_provider(buffer.clone());
            let meter_provider = create_meter_provider(buffer.clone());
            let meter = meter_provider.meter("outpost");
            let instruments = Instruments {
                ingest_duration: meter
                    .f64_histogram("outpost.ingest.duration")
                    .with_unit("s")
                    .build(),
                ingest_buckets: meter.u64_counter("outpost.ingest.buckets").build(),
                read_duration: meter.f64_histogram("outpost.read.duration").with_unit("s").build(),
                redis_memory: meter.u64_gauge("outpost.redis.memory").with_unit("By").build(),
                redis_keys: meter.u64_gauge("outpost.redis.keys").build(),
            };
            let mut state = self.state.write().expect("unpoisoned");
            state.enabled = true;
            state.tracer = Some(tracer_provider.tracer("outpost"));
            state.connection_id = Some(uuid::Uuid::new_v4().to_string());
            state.instruments = Some(instruments);
            state.buffer = Some(buffer);
            state.tracer_provider = Some(tracer_provider);
            state.meter_provider = Some(meter_provider);
        }

        /// Shuts the providers down after a last flush, as upstream's exit
        /// does.
        pub(crate) fn shutdown(&self) {
            let mut state = self.state.write().expect("unpoisoned");
            if let Some(provider) = state.tracer_provider.take() {
                let _ = provider.shutdown();
            }
            if let Some(provider) = state.meter_provider.take() {
                let _ = provider.shutdown();
            }
            state.enabled = false;
            state.tracer = None;
            state.connection_id = None;
            state.instruments = None;
        }

        /// Starts a span the way upstream's `_span` does: the connection id
        /// rides along, the sampling marks the fraction it keeps, and the
        /// guard ends the span — recording the error, when the flow hands it
        /// one.
        pub(crate) fn span(&self, name: &'static str, attributes: &[KeyValue]) -> SpanGuard {
            let state = self.state.read().expect("unpoisoned");
            let Some(tracer) = &state.tracer else { return SpanGuard { span: None } };
            let mut span = tracer.build(tracer.span_builder(name));
            let mut attributes: Vec<KeyValue> = attributes.to_vec();
            if let Some(connection_id) = &state.connection_id {
                attributes.push(KeyValue::new("outpost.connection_id", connection_id.clone()));
            }
            for attribute in attributes {
                span.set_attribute(attribute);
            }
            if is_sampled(span.span_context().trace_id()) {
                span.set_attribute(KeyValue::new(SAMPLE_RATE_ATTRIBUTE, SPAN_SAMPLE_RATE as i64));
            }
            SpanGuard { span: Some(span) }
        }

        /// Times a read for `outpost.read.duration`, with the operation and its
        /// outcome; the guard records both on every path out.
        pub(crate) fn measure_read(&self, operation: &'static str) -> ReadMeasure {
            let duration = self
                .state
                .read()
                .expect("unpoisoned")
                .instruments
                .as_ref()
                .map(|instruments| instruments.read_duration.clone());
            ReadMeasure {
                duration,
                started: Instant::now(),
                operation,
                // A read that says nothing reached the deadline unready.
                outcome: "not_ready",
            }
        }

        /// Times an ingest for `outpost.ingest.duration`, with the outcome;
        /// the guard records both on every path out.
        pub(crate) fn measure_ingest(&self) -> IngestMeasure {
            let duration = self
                .state
                .read()
                .expect("unpoisoned")
                .instruments
                .as_ref()
                .map(|instruments| instruments.ingest_duration.clone());
            IngestMeasure { duration, started: Instant::now(), outcome: "ok" }
        }

        /// Counts the buckets one event's writes touch.
        pub(crate) fn record_buckets(&self, buckets: u64) {
            if let Some(instruments) = &self.state.read().expect("unpoisoned").instruments {
                instruments.ingest_buckets.add(buckets, &[]);
            }
        }

        /// Reports the shared store's size, whatever else the merchant keeps
        /// in it, as the relay task measures it.
        pub(crate) fn record_gauges(&self, memory: u64, keys: u64) {
            if let Some(instruments) = &self.state.read().expect("unpoisoned").instruments {
                instruments.redis_memory.record(memory, &[]);
                instruments.redis_keys.record(keys, &[]);
            }
        }
    }

    /// A span started by [`Telemetry::span`]: attributes land as the flow
    /// computes them, errors mark it, and dropping it ends it.
    pub(crate) struct SpanGuard {
        span: Option<opentelemetry_sdk::trace::Span>,
    }

    impl SpanGuard {
        pub(crate) fn set_attribute(&mut self, attribute: KeyValue) {
            if let Some(span) = &mut self.span {
                span.set_attribute(attribute);
            }
        }

        /// Sets a boolean attribute: the span hooks that only mark a branch
        /// read the same on both sides of the feature gate.
        pub(crate) fn set_bool(&mut self, name: &'static str, value: bool) {
            self.set_attribute(KeyValue::new(name, value));
        }

        /// The flow failed: the error stands for itself, as upstream's
        /// `_span` records the exception and sets the status.
        pub(crate) fn error(&mut self, error: &dyn std::error::Error) {
            if let Some(span) = &mut self.span {
                span.add_event(
                    error.to_string(),
                    vec![KeyValue::new("exception.type", error_type(error))],
                );
                span.set_status(opentelemetry::trace::Status::Error {
                    description: std::borrow::Cow::Owned(error.to_string()),
                });
            }
        }

        fn take(&mut self) -> Option<opentelemetry_sdk::trace::Span> {
            self.span.take()
        }
    }

    impl Drop for SpanGuard {
        fn drop(&mut self) {
            if let Some(mut span) = self.take() {
                span.end();
            }
        }
    }

    fn error_type(_error: &dyn std::error::Error) -> &'static str {
        // The upstream clients record the exception's type; the port's errors
        // carry it in the message, and the kind names the class.
        "OutpostError"
    }

    /// A read's timing and outcome, recorded wherever the flow leaves it.
    pub(crate) struct ReadMeasure {
        duration: Option<Histogram<f64>>,
        started: Instant,
        operation: &'static str,
        outcome: &'static str,
    }

    impl ReadMeasure {
        /// The flow learned what the read came back with.
        pub(crate) fn set_outcome(&mut self, outcome: &'static str) {
            self.outcome = outcome;
        }

        /// The flow failed: the errors the harness knows keep their outcome,
        /// the redis-unavailable family marks itself, the rest are errors.
        pub(crate) fn failed(&mut self, error: &OutpostError) {
            if matches!(error, OutpostError::RedisLost | OutpostError::RedisUnavailable) {
                self.outcome = "redis_unavailable";
            } else if !matches!(
                error,
                OutpostError::NotReady
                    | OutpostError::NotReadyExtremum
                    | OutpostError::UnknownMeter(_)
                    | OutpostError::Timeout
            ) {
                self.outcome = "error";
            }
        }
    }

    impl Drop for ReadMeasure {
        fn drop(&mut self) {
            if let Some(duration) = &self.duration {
                duration.record(
                    self.started.elapsed().as_secs_f64(),
                    &[
                        KeyValue::new("outpost.read.operation", self.operation),
                        KeyValue::new("outpost.read.outcome", self.outcome),
                    ],
                );
            }
        }
    }

    /// An ingest's timing and outcome, recorded wherever the flow leaves it.
    pub(crate) struct IngestMeasure {
        duration: Option<Histogram<f64>>,
        started: Instant,
        outcome: &'static str,
    }

    impl IngestMeasure {
        /// The flow failed: the ingest counts as an error whatever it was.
        pub(crate) fn failed(&mut self) {
            self.outcome = "error";
        }
    }

    impl Drop for IngestMeasure {
        fn drop(&mut self) {
            if let Some(duration) = &self.duration {
                duration.record(
                    self.started.elapsed().as_secs_f64(),
                    &[KeyValue::new("outpost.outcome", self.outcome)],
                );
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use opentelemetry::trace::Tracer;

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
}

#[cfg(not(feature = "usage-tracking-telemetry"))]
mod reporting {
    //! The inert surface the client's hooks call when the feature is off:
    //! every guard records nothing and every method is a no-op.

    use crate::outpost::errors::OutpostError;

    /// A stand-in key: the hooks build attribute pairs regardless, so the
    /// feature-off surface takes the same arguments and drops them.
    #[derive(Debug, Clone, Copy)]
    pub(crate) struct KeyValue;

    impl KeyValue {
        pub(crate) fn new<K, V>(_key: K, _value: V) -> Self {
            KeyValue
        }
    }

    /// The inert buffer: `take` answers empty and `put_back` keeps nothing,
    /// so the push returns before it reaches the script.
    #[derive(Debug, Default)]
    pub(crate) struct TelemetryBuffer;

    impl TelemetryBuffer {
        pub(crate) fn take(&self) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
            (Vec::new(), Vec::new())
        }

        pub(crate) fn put_back(&self, _spans: Vec<Vec<u8>>, _metrics: Vec<Vec<u8>>, _cap: usize) {}
    }

    /// The inert reporting surface. The marker field keeps the
    /// feature-off build from treating the type as a unit struct, so the
    /// one construction site reads identically on both sides of the gate.
    #[derive(Default)]
    pub(crate) struct Telemetry {
        _inert: (),
    }

    impl Telemetry {
        pub(crate) fn is_enabled(&self) -> bool {
            false
        }

        pub(crate) fn take_buffer(&self) -> Option<std::sync::Arc<TelemetryBuffer>> {
            Some(std::sync::Arc::new(TelemetryBuffer))
        }

        pub(crate) fn start(&self) {}

        pub(crate) fn shutdown(&self) {}

        pub(crate) fn span(&self, name: &'static str, attributes: &[KeyValue]) -> SpanGuard {
            let _ = (name, attributes);
            SpanGuard {}
        }

        pub(crate) fn measure_read(&self, operation: &'static str) -> ReadMeasure {
            ReadMeasure { operation }
        }

        pub(crate) fn measure_ingest(&self) -> IngestMeasure {
            IngestMeasure {}
        }

        pub(crate) fn record_buckets(&self, buckets: u64) {
            let _ = buckets;
        }

        pub(crate) fn record_gauges(&self, memory: u64, keys: u64) {
            let _ = (memory, keys);
        }
    }

    pub(crate) struct SpanGuard;

    impl SpanGuard {
        pub(crate) fn set_attribute(&mut self, attribute: KeyValue) {
            let _ = attribute;
        }

        pub(crate) fn set_bool(&mut self, name: &'static str, value: bool) {
            let _ = (name, value);
        }

        pub(crate) fn error(&mut self, error: &dyn std::error::Error) {
            let _ = error;
        }
    }

    /// Dropping a guard ends its span on the feature-on side; the inert
    /// one ends nothing, but implements `Drop` so the flow's `drop` calls
    /// read identically on both sides of the feature gate.
    impl Drop for SpanGuard {
        fn drop(&mut self) {}
    }

    pub(crate) struct ReadMeasure {
        operation: &'static str,
    }

    impl ReadMeasure {
        pub(crate) fn set_outcome(&mut self, outcome: &'static str) {
            let _ = outcome;
        }

        pub(crate) fn failed(&mut self, error: &OutpostError) {
            let _ = (self.operation, error);
        }
    }

    pub(crate) struct IngestMeasure;

    impl IngestMeasure {
        pub(crate) fn failed(&mut self) {}
    }

    // The feature-off measures keep the same lifetime shape as the real
    // ones so the hooks share one syntax; nothing times anything.
}

#[cfg(feature = "usage-tracking-telemetry")]
pub(crate) use opentelemetry::KeyValue;
#[cfg(feature = "usage-tracking-telemetry")]
pub(crate) use reporting::*;
#[cfg(not(feature = "usage-tracking-telemetry"))]
pub(crate) use reporting::*;
