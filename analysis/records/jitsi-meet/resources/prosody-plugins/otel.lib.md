---
id: jitsi-meet:resources/prosody-plugins/otel.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/otel.lib.lua
lang: lua
loc: 203
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: replace
risk: low
requirements: []
touchpoints: ["OTLP/HTTP ExportTraceServiceRequest", "traceparent (W3C trace context)"]
rust_crates: [opentelemetry, opentelemetry-otlp, tracing]
perf_items: 1
tests_to_port: ["tests/prosody/lua/otel_spec.lua"]
fixtures_needed: ["otlp/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_trace.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_test_observer_http.lua]]"
---
## Purpose

A minimal OpenTelemetry tracing library adapted to Prosody. It provides Span, Processor, Exporter, and Tracer objects that emit one OTLP/HTTP JSON `ExportTraceServiceRequest` per span (jitsi-meet:resources/prosody-plugins/otel.lib.lua:1-10).

## In the system

The only consumer is `mod_trace.lua`, which builds one Tracer (`prosody`/`muc`) at load and creates one span per traced colibri2 IQ (mod_trace.lua:11-13, 39-43). The test stack points the exporter at the `/test-observer/otlp-traces` mock in `mod_test_observer_http.lua` (mod_test_observer_http.lua:389-402).

## Behavior notes

1. `Span.new` generates a random 16-byte hex trace id (or inherits the parent context's) and an 8-byte hex span id, and stamps `time.now()` (otel.lib.lua:60-72).
2. `Span:encode` produces the OTLP JSON span shape: ids, name, nanosecond start/end, attributes array, kind defaulting to INTERNAL, status defaulting to OK (otel.lib.lua:84-98).
3. `Span:end_span` pushes the span straight into the processor, which calls the exporter once per span; there is no batching, no queue, and no size cap (otel.lib.lua:79-82, 115-117).
4. The exporter builds a one-span `resource_spans` envelope with `resource.attributes[service.name]` and `scope_spans[0].scope.name`, then POSTs it with `net.http` and logs non-200 responses (otel.lib.lua:135-174).
5. The exporter's HTTP callback never retries and drops failures after one error log (otel.lib.lua:168-173).
6. `Tracer:start_span` is the only factory; attributes exist (`set_attribute`) but the in-tree consumer sets none (otel.lib.lua:74-77, 199-201).

## Rust design

Decision: replace. The standard `opentelemetry` + `opentelemetry-otlp` crates cover facts 1-6 with a production-grade exporter. Keep only the upstream-visible contract: the span is a zero-duration marker under the incoming W3C trace context (see the `mod_trace.lua` record), the resource attribute is `service.name=prosody`, and the scope name is `muc`. Configure the OTLP exporter with `tokio::spawn` delivery so export never blocks the stanza path, matching fact 4's async HTTP. A batch span processor changes collector-side grouping but not span content, which is wire-safe.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Batch spans with the SDK's BatchSpanProcessor instead of one HTTP POST per span | One request per flush window instead of per IQ | low | Checklist item 4 (docs/10-performance-playbook.md#5): upstream does one syscall path per span (fact 3); a trace-enabled deployment under a conference-modify burst would open one HTTP request per IQ. Span content stays identical |

## Tests and fixtures

Port `tests/prosody/lua/otel_spec.lua` (jitsi-meet:tests/prosody/lua/otel_spec.lua) as the shape contract: it stubs Prosody and asserts the encoded envelope. Fixtures under `otlp/`: one captured `ExportTraceServiceRequest` body from the mock endpoint to diff against the Rust exporter output.

## Open questions

1. Whether any production deployment points `otlp_endpoint` at a collector that requires the protobuf OTLP encoding rather than JSON. Resolve from deployment configs (docker-jitsi-meet) before finalizing the exporter setup. Unverified. blocked: protobuf-vs-JSON OTLP collector requirement — deployment survey (docker-jitsi-meet otlp_endpoint users)
