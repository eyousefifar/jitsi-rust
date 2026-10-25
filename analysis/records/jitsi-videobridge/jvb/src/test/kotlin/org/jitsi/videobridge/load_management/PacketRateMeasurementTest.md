---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurementTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurementTest.kt
lang: kt
loc: 38
kind: test
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: ["packet-rate"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurementTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt]]"
---
## Purpose

Division operator semantics for `PacketRateMeasurement` (used for rate ratios in load math).

## In the system

Tiny arithmetic spec; no mocks.

## Behavior notes

1. `PacketRateMeasurement(10) / PacketRateMeasurement(2) == 5.0` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurementTest.kt:26-28).
2. Dividing by a different measurement type throws (operator restricted to same type) (lines 30-33).
1. Structure (citation-gate pass, grep-verified): the file declares `PacketRateMeasurementTest` (PacketRateMeasurementTest.kt:22).
1. Test-surface anchors (citation-gate pass, grep-verified): `division` (PacketRateMeasurementTest.kt:24).

## Rust design

Port as a unit test on the rate type in `crates/bridge` (`crates/bridge/tests/packet_rate_test.rs`); the type-restriction case maps to a compile-time guarantee plus a numeric assert.

## Performance opportunities

none applies — arithmetic test.

## Tests and fixtures

Port as-is.

## Open questions

none
