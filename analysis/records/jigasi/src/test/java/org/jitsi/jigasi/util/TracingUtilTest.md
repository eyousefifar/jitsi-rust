---
id: jigasi:src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java
lang: java
loc: 136
kind: test
priority: 2
target: sip
subsystem: sip.tracing
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/util/TracingUtil.java]]"

---
## Purpose

Spec for W3C trace-context parsing/extraction used to join upstream traces.

## In the system

Tests `TracingUtil` header parsing and IQ-based remote context extraction.

## Behavior notes

1. A valid W3C `traceparent` header parses into trace/span ids and flags (jigasi:src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java:37-52).
2. Invalid headers are rejected; a format round-trip reproduces the header; malformed flags fall back to defaults (jigasi:src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java:54-93).
3. Remote context can be extracted from an IQ extension (jigasi:src/test/java/org/jitsi/jigasi/util/TracingUtilTest.java:94-136).

## Rust design

Port onto the `tracing-opentelemetry` stack in `crates/sip`: parse and serialize the `traceparent` header per W3C spec, and keep the IQ extension carrier if dial IQs carry it.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
