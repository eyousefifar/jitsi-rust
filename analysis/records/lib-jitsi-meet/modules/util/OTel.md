---
id: lib-jitsi-meet:modules/util/OTel.ts
repo: lib-jitsi-meet
path: modules/util/OTel.ts
lang: ts
loc: 61
kind: source
priority: 2
target: client
subsystem: client.util
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["trace-parent@jitsi:opentelemetry"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/util/XMLUtils.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

`TraceParentExtension` parses and serializes the W3C trace-context element `<traceparent xmlns="jitsi:opentelemetry">` carried in Jingle IQs (lib-jitsi-meet:modules/util/OTel.ts:3-7).

## In the system

Used by `JingleSessionPC` to propagate trace context across the focus; matches the colibri2 `<trace-parent>` element in docs/04.

## Behavior notes

1. Parsing requires all three attributes `trace_id`, `parent_id`, `trace_flags`; any missing attribute yields null (lib-jitsi-meet:modules/util/OTel.ts:22-48).
2. The element namespace is the literal string `jitsi:opentelemetry` (lib-jitsi-meet:modules/util/OTel.ts:4).

## Rust design

No port. The `protocol` crate models the element; the `focus` crate must accept it and continue the trace so client-to-focus spans stay connected.

## Performance opportunities

None applies. One element per IQ (docs/10-performance-playbook.md#5).

## Tests and fixtures

Fixture: one jingle IQ carrying `traceparent` for protocol-crate parsing tests. Not required by this record alone.

## Open questions

none
