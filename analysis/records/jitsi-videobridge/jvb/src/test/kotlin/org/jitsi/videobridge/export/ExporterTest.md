---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt
lang: kt
loc: 136
kind: test
priority: 2
target: bridge
subsystem: media.recording-export
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["recording start/stop", "json events"]
rust_crates: [tokio, serde_json, mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/Exporter.kt]]"
---

## Purpose

Pins how raw `start`/`stop` source events become sending-change callbacks: only events carrying a talk timestamp count, and ping/pong keeps the export alive.

## In the system

Records `(sourceName, sending, timestamp)` triples via a `Change` data class; uses a fake/controlled executor for the ping timeout future.

## Behavior notes

1. A `start` with a talk timestamp fires `sending=true` with the source name "55555555-a0.hi" and ts 384000 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt:57-65).
2. A `stop` with a talk timestamp fires `sending=false` (ts 960000); plain start/stop without timestamps fire nothing (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt:67-89).
3. A matching pong cancels the pending ping timeout, clears `pingTimeoutFuture`, and updates `lastPongReceivedMs` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/export/ExporterTest.kt:93-104).

## Rust design

Port as `crates/bridge/tests/exporter_test.rs`: drive with synthetic JSON events; assert the Change tuples; simulate pong with an injected clock. Vectors: the source name string and the 384000/960000 timestamps.

## Performance opportunities

none applies — event-interpretation test.

## Tests and fixtures

Port as-is; the start/stop JSON event shapes are the fixtures.

## Open questions

none
