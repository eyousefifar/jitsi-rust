---
id: jitsi-meet:resources/prosody-plugins/mod_trace.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_trace.lua
lang: lua
loc: 46
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: low
requirements: []
touchpoints: ["`conference-modify`@jitsi:colibri2", "traceparent (W3C trace context)"]
rust_crates: [tracing, opentelemetry, reqwest]
perf_items: 0
tests_to_port: ["tests/prosody/mod_trace_spec.js"]
fixtures_needed: ["otlp/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/otel.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_test_observer_http.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]]]"
---
## Purpose

Distributed-tracing tap for the colibri2 control plane. On every `conference-modify` IQ that carries a `traceparent` element it exports one OpenTelemetry span to an OTLP/HTTP endpoint, then rewrites `traceparent@parent_id` so the next hop parents onto Prosody's span (jitsi-meet:resources/prosody-plugins/mod_trace.lua:24-46).

## In the system

The only consumer of `otel.lib.lua`; it builds Exporter, Processor, and Tracer (`service.name=prosody`, scope `muc`) at load (mod_trace.lua:11-13). The exporter posts with Prosody's `net.http`, so export never blocks the stanza path (otel.lib.lua:160-173). The test harness replaces the OTLP endpoint with the `/test-observer/otlp-traces` mock of `mod_test_observer_http.lua` (mod_test_observer_http.lua:389-402). jicofo writes the trace context onto colibri2 IQs; the Prosody side only observes and extends it.

## Behavior notes

1. Disabled entirely when `otlp_endpoint` is unset; the module returns before wiring anything (mod_trace.lua:4-9).
2. The `iq/full` hook runs at priority 1, before Prosody's default handling (mod_trace.lua:46).
3. It inspects only the first child tag and requires name `conference-modify` with xmlns `jitsi:colibri2`; anything else returns nil and leaves the IQ untouched (mod_trace.lua:25-32).
4. A `traceparent` child is required. Missing one means no span and no rewrite (mod_trace.lua:34-37).
5. The span uses the incoming `trace_id` and `parent_id` attributes verbatim, is ended immediately, and is therefore a zero-duration marker span (mod_trace.lua:39-43).
6. The hook then mutates the live stanza: `traceparent.attr.parent_id = span.span_id`, so the forwarded IQ carries Prosody's span as the parent of the next hop (mod_trace.lua:45).
7. `find_tag` is a linear scan over the IQ's tags; colibri2 IQs carry few children, so the cost is bounded (mod_trace.lua:15-22).

## Rust design

Port as a thin middleware layer in the `xmpp` crate's IQ router: a `TraceMiddleware` that, on `ConferenceModify` stanzas carrying a `Traceparent { trace_id, parent_id }` extension, emits one finished span through the `opentelemetry` crate's OTLP HTTP exporter and stamps its own span id back into the extension before forwarding (facts 3-6). Use the standard `tracing`/`opentelemetry` stack instead of porting `otel.lib.lua`'s hand-rolled model; keep the zero-duration semantics so a collector sees the same shape. Export must stay fire-and-forget: never await the HTTP post inside the stanza task (fact exporter behavior, otel.lib.lua:160-173).

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the hook runs once per `conference-modify`, a rare control-plane IQ, not per packet or per message burst. One random-hex id pair and one buffered JSON body per event; at docs/10 gate M3 scale (100 endpoints) this is noise.

## Tests and fixtures

Port `tests/prosody/mod_trace_spec.js` (jitsi-meet:tests/prosody/mod_trace_spec.js). It drives a conference-modify IQ with a traceparent through a real Prosody and asserts the exported span on the mock endpoint. Fixtures under `otlp/`: one ExportTraceServiceRequest body with the marker span, plus a conference-modify IQ before and after the parent_id rewrite (covers facts 5-6).

## Open questions

1. Which component forwards the rewritten IQ, and whether the bridge ever reads `traceparent` (the rewrite only matters if the stanza travels on). Resolve by grepping jitsi-videobridge for traceparent/OTEL during the bridge port. Unverified. resolved: the bridge consumes trace context (opentelemetry references in jitsi-videobridge Conference.java) — the rewrite matters when the stanza crosses components; keep it
