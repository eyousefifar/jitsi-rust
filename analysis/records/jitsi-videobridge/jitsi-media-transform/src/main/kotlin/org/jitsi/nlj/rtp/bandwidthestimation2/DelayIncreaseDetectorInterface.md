---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayIncreaseDetectorInterface.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayIncreaseDetectorInterface.kt
lang: kt
loc: 36
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
---
## Purpose

Contract for the one-bit-per-packet delay trend detector: `update` receives one inter-arrival sample (arrival-time delta, send-time delta, timestamps, packet size, and whether the deltas were computable), and `state` returns the current `BandwidthUsage` verdict. Port of WebRTC `delay_increase_detector_interface.h` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayIncreaseDetectorInterface.kt:19-24).

## In the system

Exactly one implementation exists, `TrendlineEstimator` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt:36). Exactly one consumer, `DelayBasedBwe`, holds it as `delayDetector`, feeds it per acknowledged packet, and reads `state()` for the AIMD input and for the recovered-from-overuse transition (DelayBasedBwe.kt:46, 76-85, 121-128, 146, 179, 202). The interface exists so `DelayBasedBwe` stays decoupled from the detector flavor, matching WebRTC where other detectors (e.g. the fixed-gradient one) existed.

## Behavior notes

1. `update` takes `recvDeltaMs` and `sendDeltaMs` as doubles, `sendTimeMs` and `arrivalTimeMs` as epoch milliseconds, `packetSize` as a long, and `calculatedDeltas` as a boolean (DelayIncreaseDetectorInterface.kt:25-33).
2. `state()` returns `BandwidthUsage` from BweDefines.kt:59-64 (DelayIncreaseDetectorInterface.kt:35).
3. The `calculatedDeltas = false` contract: the sample lacks a valid delta pair and the implementation must skip it; `TrendlineEstimator.update` returns immediately when the flag is false (TrendlineEstimator.kt:139-141). `DelayBasedBwe` forwards the flag from `InterArrivalDelta.computeDeltas` unchanged (DelayBasedBwe.kt:121-128).
4. All time values are already reduced to milliseconds; no `Instant` crosses this boundary (DelayIncreaseDetectorInterface.kt:26-31).

## Rust design

In `bridge::bwe`, either a `trait DelayIncreaseDetector { fn update(&mut self, recv_delta_ms: f64, send_delta_ms: f64, send_time_ms: i64, arrival_time_ms: i64, packet_size: i64, calculated_deltas: bool); fn state(&self) -> BandwidthUsage; }` implemented by `TrendlineEstimator`, or no trait at all: `DelayBasedBwe` binds the concrete `TrendlineEstimator` and the interface adds only indirection (see the DelayBasedBwe record). Recommendation: keep the trait only if a second detector is planned; otherwise port it as the method signature of `TrendlineEstimator` and document the former interface in the module docs. Keep the millisecond-unit boundary as-is; it avoids `Duration` conversions on the per-packet path.

## Performance opportunities

None applies. This file declares two method signatures; it allocates nothing and runs no code (DelayIncreaseDetectorInterface.kt:25-36). Checklist items 1-6 of docs/10-performance-playbook.md#5 have no surface here.

## Tests and fixtures

No dedicated test targets the interface. Its contract is pinned by `TrendlineEstimatorTest.kt` (the only implementation) and by `DelayBasedBweTest.kt` through `state()` transitions. Port both suites; see the respective records. No fixtures.

## Open questions

1. Whether to keep the trait in Rust given a single implementation. Resolve when `bridge::bwe` module structure is finalized; dropping it costs nothing behaviorally. blocked: port design decision at the bridge::bwe module structure step (trait vs direct type); behavior identical either way
