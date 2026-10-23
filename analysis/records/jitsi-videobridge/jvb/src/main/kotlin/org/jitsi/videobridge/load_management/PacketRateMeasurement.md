---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt
lang: kt
loc: 56
kind: source
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port:
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurementTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadMeasurement.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateLoadSampler.kt]]"
---
## Purpose

The `JvbLoadMeasurement` for bridge RTP packet rate in packets per second, with its two
config thresholds. The default load measurement type.

## In the system

Produced by `PacketRateLoadSampler`; used as threshold type by `PacketRateLoadManager`
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:149-155).

## Behavior notes

1. `getLoad()` returns the rate as a double; `div` requires the same concrete type and
   divides rates
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt:22-30).
2. Config keys `...packet-rate.load-threshold` and `...packet-rate.recovery-threshold`
   convert longs into measurements (PacketRateMeasurement.kt:45-56).

## Rust design

Port as `PacketRateMeasurement(u64)` implementing the shared `LoadMeasurement` trait (see
the `JvbLoadMeasurement` record); the trait removes the runtime cross-type check of fact 1.
Threshold keys stay identical for config parity.

## Performance opportunities

none applies — value type only.

## Tests and fixtures

Port `PacketRateMeasurementTest.kt` (division semantics, including the integer/divisor
casts). Fixture: none.

## Open questions

- none
