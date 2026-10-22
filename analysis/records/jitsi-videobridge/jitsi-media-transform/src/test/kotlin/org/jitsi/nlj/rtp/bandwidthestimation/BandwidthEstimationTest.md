---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt
lang: kt
loc: 247
kind: test
priority: 2
target: bridge
subsystem: media.estimation
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [RTCP, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt]]"
---

## Purpose

Closed-loop simulation test for `GoogleCcEstimator` through the `BandwidthEstimator` interface: a fixed-rate sender pushes packets through a rate-limited bottleneck plus 200 ms delay, and the estimator must converge on the bottleneck rate.

## In the system

Acceptance check for the `GoogleCcEstimator` and `BandwidthEstimator` records. The file also defines the reusable simulation harness (`PacketGenerator`, `PacketBottleneck`, `PacketDelayer`, `PacketReceiver`) built on `FakeScheduledExecutorService`.

## Behavior notes

1. The harness pipeline is generator (default 1250-byte packets, SSRC `0xcafebabe`) into an ordered bottleneck queue into a fixed 200 ms delay into the receiver, which calls `processPacketArrival`, `feedbackComplete`, `onRttUpdate`, and `getCurrentBw` per packet (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt:109-203, 220-226).
2. The loop is closed: the receiver writes the current estimate back into `generator.rate`, and `FixedRateSender` reschedules on every rate change by recomputing the inter-packet delay from the new rate (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt:59-84, 226).
3. Pass rule: after 120 simulated seconds against a 4 Mbps bottleneck, `estimator.getCurrentBw` must lie within 4 Mbps / 1.2 and 4 Mbps * 1.2 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt:231-243).
4. The diagnostic context carries the bridge's real fields (`conf_name`, `conf_creation_time_ms`, `endpoint_id`), so estimator logging shape matches production (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt:211-215).

## Rust design

`decision: port`. Target `crates/bridge::estimation::google_cc::tests` behind the `GoogleCcEstimator` port. Port the harness as a deterministic simulation over a `tokio::time`-free fake scheduler (a `BinaryHeap` of `(Instant, event)` driven by `advance()`), since the point is estimator convergence, not async behavior. The +-20% convergence window at 120 s and the per-packet call order (fact 1) are the acceptance checks.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `GoogleCcEstimator` and `BandwidthEstimator` records' `tests_to_port`. Vector extracts worth porting: 200 ms RTT, 4 Mbps bottleneck, 1250-byte packets, 120 s horizon, the ±20% pass band. No binary fixtures.

## Open questions

The upstream pass band (±20%) may be loose for a converged trendline estimator; if the Rust port overshoots systematically, tighten after measuring, and record why.
