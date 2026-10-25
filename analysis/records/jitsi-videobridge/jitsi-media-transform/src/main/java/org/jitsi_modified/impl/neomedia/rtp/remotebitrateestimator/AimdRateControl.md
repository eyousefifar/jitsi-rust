---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java
lang: java
loc: 532
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [REMB]
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlInput.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlRegion.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlState.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LinkCapacityEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt]]"
---
## Purpose

AIMD rate controller for the receive-side GCC estimator. It holds the current bitrate estimate. It raises the rate additively near an estimated maximum, multiplicatively when the maximum is unknown, and cuts the rate multiplicatively (factor `beta`) on over-use. This is a Java port of `webrtc/modules/remote_bitrate_estimator/aimd_rate_control.cc` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java:22-32).

## In the system

Only `RemoteBitrateEstimatorAbsSendTime` constructs it, as the field `remoteRate` (RemoteBitrateEstimatorAbsSendTime.java:130, 169). That class calls `update`, `updateBandwidthEstimate`, `setRtt`, `getFeedBackInterval`, `isTimeToReduceFurther`, and `setMinBitrate` from its `synchronized` methods (RemoteBitrateEstimatorAbsSendTime.java:180-395). `GoogleCcEstimator` owns the estimator and forwards its `latestEstimate` into `SendSideBandwidthEstimation`, which feeds the allocator threshold semantics of R-mx-004 (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:54-56, 82-83; docs/02-media-plane.md#5 items 4-5). The estimate leaves the bridge inside REMB packets for legacy senders (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt:130-144).

## Behavior notes

Constants: default RTT 200 ms, init window 5000 ms, first-estimate expiry 10000 ms, feedback interval clamp [200, 1000] ms, RTCP size 80 bytes, incoming-bitrate hysteresis 1.05 (AimdRateControl.java:43-57).

1. State: `currentBitrateBps`, `minConfiguredBitrateBps`, `beta`, `avgMaxBitrateKbps`, `varMaxBitrateKbps`, `rateControlState`, `rateControlRegion`, `rtt`, `timeLastBitrateChange`, `timeFirstIncomingEstimate`, `bitrateIsInitialized`, `updated`, and a reused `currentInput` (AimdRateControl.java:59-90). `reset()` seeds the estimate at 30000000 bps (comment: the max-configured value), `beta = 0.85`, `varMaxBitrateKbps = 0.4`, state Hold, region MaxUnknown (AimdRateControl.java:376-400). The default minimum comes from `RemoteBitrateEstimatorAbsSendTime.kDefaultMinBitrateBps` (AimdRateControl.java:376-379; RemoteBitrateEstimatorAbsSendTime.java:41).
2. `update` seeds the estimate from the incoming rate: after more than 5000 ms of positive incoming rate, `currentBitrateBps = incomingBitRate` and `bitrateIsInitialized = true`; if no positive rate is seen within 10000 ms the clock restarts (AimdRateControl.java:428-463).
3. `update` always keeps a pending over-use fresh: while a not-yet-consumed over-use input exists, only `noiseVar` and `incomingBitRate` are refreshed; the over-use state is never overwritten (AimdRateControl.java:465-476).
4. `changeBitrate` returns unchanged when nothing was updated, or when the estimate is uninitialized and the input is not over-use. An over-use acts even before initialization (AimdRateControl.java:128-137).
5. State machine: Normal + Hold goes to Increase; Overusing goes to Decrease; Underusing goes to Hold (AimdRateControl.java:260-283).
6. Increase in region NearMax is additive. Response time is `rtt + 100` ms. The increase is `max(1000, beta_time * avgPacketSizeBits)` bits, where `avgPacketSizeBits` assumes 30 frames/s and 1200-byte packets, and `beta_time = min(elapsed/responseTime, 1)` (halved when `inExperiment`, which the tree never sets) (AimdRateControl.java:98-121, 163-174, 399).
7. Increase in region MaxUnknown (or AboveMax) is multiplicative: `alpha = 1.08 ^ min(elapsed, 1000)/1000`, gain `max(bitrate * (alpha - 1), 1000)` bps (AimdRateControl.java:175-184, 360-374).
8. In Increase, if the incoming rate exceeds `avgMaxBitrateKbps + 3 * sqrt(varMax * avgMax)` kbps, the max estimate is declared unknown (`avgMaxBitrateKbps = -1`, region MaxUnknown) (AimdRateControl.java:154-162).
9. Decrease: clamp to the configured minimum when the incoming rate is below it. Otherwise set `currentBitrateBps = beta * incomingBitrateBps` (0.85). If that would raise the rate while over-using, fall back to `beta * avgMaxBitrateKbps * 1000` when the region is known, then cap at the current rate. Enter region NearMax, then state Hold (AimdRateControl.java:189-224).
10. Decrease resets `avgMaxBitrateKbps` to -1 when the incoming rate fell more than `3 * std` below the average max (AimdRateControl.java:214-218).
11. `updateMaxBitRateEstimate` smooths `avgMaxBitrateKbps` with alpha 0.05 and keeps the normalized variance clamped to [0.4, 2.5] (AimdRateControl.java:501-531).
12. Final guard: when the incoming rate is above 100000 bps or the estimate above 150000 bps, and the estimate exceeds 1.5x the incoming rate, the change is reverted (AimdRateControl.java:231-238).
13. `getFeedBackInterval` sizes RTCP to 5 percent of the current rate (80-byte packets), clamped to [200, 1000] ms (AimdRateControl.java:303-315). The caller uses it to rate-limit estimate updates (RemoteBitrateEstimatorAbsSendTime.java:281-296).
14. `isTimeToReduceFurther` returns true when `max(min(rtt,200),10)` ms elapsed since the last change, or when the valid estimate exceeds the incoming rate by more than 5 percent (AimdRateControl.java:332-347).
15. `setEstimate` seeds a valid estimate directly (AimdRateControl.java:402-407); `setMinBitrate` also raises the current estimate to the new minimum (AimdRateControl.java:409-413).
16. Several arithmetic fields are Java `float` (32-bit): `avgMaxBitrateKbps`, `varMaxBitrateKbps`, `beta`, `incomingBitrateKbps`, `stdMaxBitRate` (AimdRateControl.java:61-90, 143-147). The float precision is observable in trace output and in long-run drift.

## Rust design

A plain `struct AimdRateControl` with no I/O and no async. Own methods only. The caller (`RemoteBitrateEstimatorAbsSendTime` port) keeps it as a field and serializes access; see the linked record.

- Use `f32` for `avg_max_bitrate_kbps`, `var_max_bitrate_kbps`, `beta`, `incoming_bitrate_kbps`, and `std_max_bit_rate` to reproduce the 32-bit arithmetic of fact 16. Use `f64`/`i64` elsewhere.
- `RateControlInput` becomes a `Copy` struct (linked record). The reused `currentInput` field becomes a plain `Option<RateControlInput>`-style pending slot.
- `RateControlState` and `RateControlRegion` become Rust enums (linked records). Note `kRcAboveMax` is never assigned anywhere in this class; only NearMax and MaxUnknown are set (AimdRateControl.java:160, 212).
- `updated` becomes a bool consumed by `change_bitrate`, mirroring facts 3-4.
- Times are `i64` milliseconds, with -1 sentinels replaced by `Option<i64>` where the distinction matters.
- Trace points (`aimd_region`, `aimd_state`, `aimd_estimate`, `aimd_rtt`) become `tracing` events behind the trace level, preserving the time-series fields (AimdRateControl.java:251-257, 294-300, 415-423, 487-494).
- `additiveRateIncrease` throws on `responseTimeMs <= 0` (AimdRateControl.java:103-104). The port returns a typed error or makes it unreachable, because `rtt + 100` is always positive.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per message: zero after construction; the input object is reused (AimdRateControl.java:69-70, 465-476).
2. Copies: none; scalar state only.
3. Locks: none inside. The caller holds one monitor per packet (RemoteBitrateEstimatorAbsSendTime.java:200); that cost belongs to the linked caller record.
4. Syscalls: none.
5. At 10x scale: `updateBandwidthEstimate` runs only when the caller's update gate opens, at most once per `getFeedBackInterval` (200-1000 ms) per stream (RemoteBitrateEstimatorAbsSendTime.java:281-311). Cost is a few dozen float ops. Nothing breaks first.
6. Techniques: none applies. The unit is already allocation-free and runs off the per-packet path (docs/10-performance-playbook.md#2). Preserve that in Rust; do not add allocation for the `Copy` input.

## Tests and fixtures

No upstream test covers this class; `jitsi-media-transform/src/test` has no reference to this package (verified by grep of the test tree). `tests_to_port` is empty for that reason. The port must add golden tests: seed sequences for facts 2, 6, 7, 9, 12, 13 (timestamps, incoming rates, RTT) with expected `current_bitrate_bps` after each step. Model them on `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControlTest.kt`, which tests the newer GoogCC2 AimdRateControl, a different class. No wire fixture is needed; this is pure logic.

## Open questions

1. The webrtc C++ constants this file diverges from cannot be checked in `reference/` (reference/webrtc is webrtc-rs, whose checkout here contains only the high-level API — no bandwidth-estimation internals). Resolve against `webrtc/modules/remote_bitrate_estimator/aimd_rate_control.cc` if a mirror is added. blocked: needs a libwebrtc C++ checkout under `reference/`; neither jitsi-videobridge nor webrtc-rs carries `aimd_rate_control.cc`.
2. The config default for `jmt.bwe.overuse-detector.initial-threshold` and `overusing-time-threshold` lives in the Jitsi config layer, not this file. resolved: shipped defaults are `initial-threshold = 25.0` and `overusing-time-threshold = 100.0` (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:42-44).
