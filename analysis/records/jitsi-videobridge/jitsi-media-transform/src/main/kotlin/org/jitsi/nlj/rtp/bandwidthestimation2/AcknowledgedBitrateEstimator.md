---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt
lang: kt
loc: 62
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
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorInterface.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
---

## Purpose

Thin acknowledged-bitrate estimator: it feeds each acknowledged packet (from transport-cc feedback) into a windowed `BitrateEstimator` and forwards the ALR state to it. It adds one behavior of its own: after the ALR ends, it tells the estimator to expect a fast rate change once, for packets sent after the ALR end time. It is a port of WebRTC `acknowledged_bitrate_estimator.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimator.kt:22-29).

## In the system

Implements `AcknowledgedBitrateEstimatorInterface`. In the production wiring it is NOT the active implementation: `GoogCcNetworkController` builds the estimator through `AcknowledgedBitrateEstimatorInterface.create()` with default settings at construction and on route change, and the default settings enable `RobustThroughputEstimator` instead (GoogCcNetworkController.kt:88, 713; AcknowledgedBitrateEstimatorInterface.kt:38-46). So this class is the fallback engine, exercised only when `enabled` is configured false. The controller feeds it the receive-time-sorted feedback vector on every transport-cc report and reads `bitrate()` for the acknowledged rate (GoogCcNetworkController.kt:377-379), sets `setAlr` from the ALR detector (GoogCcNetworkController.kt:173), and sets `setAlrEndedTime` on ALR exit (GoogCcNetworkController.kt:371-375).

## Behavior notes

1. State is two fields: `alrEndedTime: Instant?` and `inAlr: Boolean`; the estimator itself is injected (AcknowledgedBitrateEstimator.kt:27-33).
2. `incomingPacketFeedbackVector` first runs `check()` that the vector is sorted by receive time; an unsorted vector throws `IllegalStateException` (AcknowledgedBitrateEstimator.kt:35-36, 60-62). This guard is a local addition over WebRTC.
3. Per packet: if `alrEndedTime` is set and the packet's send time is after it, call `expectFastRateChange()` once and clear the timestamp (AcknowledgedBitrateEstimator.kt:38-41).
4. The acknowledged sample is `sentPacket.size + sentPacket.priorUnackedData`, passed to `bitrateEstimator.update(receiveTime, sample, inAlr)` (AcknowledgedBitrateEstimator.kt:42-43).
5. `bitrate()` and `peekRate()` delegate directly (AcknowledgedBitrateEstimator.kt:47-49).
6. `setAlr` and `setAlrEndedTime` are plain setters (AcknowledgedBitrateEstimator.kt:51-57).

## Rust design

A struct `AcknowledgedBitrateEstimator { inner: BitrateEstimator, alr_ended_time: Option<Instant>, in_alr: bool }` implementing a `trait AcknowledgedBitrateEstimator` shared with `RobustThroughputEstimator` (see the interface record). The sorted-input check becomes `assert`-style debug validation or a typed error; upstream treats unsorted input as a programming error, so `debug_assert!` plus documented precondition is faithful. The class is synchronous, single-owner (the endpoint's BWE task), no locks.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): this runs once per transport-cc feedback message, not per packet. Allocations inside the loop: zero; the input list is allocated by the caller. Locks: none. Syscalls: none. At 10x scale nothing here breaks. One shared observation with its caller: `GoogCcNetworkController` sorts the same report twice per feedback (GoogCcNetworkController.kt:377, 380), each `sortedByReceiveTime()` filtering and allocating (NetworkTypes.kt:199).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Sort the receive-time view once per feedback message and share it between the acknowledged estimator and the probe scan | Removes one filter+sort allocation per RTCP feedback message per endpoint | low | Checklist item 1: per-message allocation on the control path multiplied by endpoints; pure refactor, no behavior change |

## Tests and fixtures

Port `AcknowledgedBitrateEstimatorTest.kt`. It spies `BitrateEstimator` and verifies the delegation order: per-packet `update` calls, the one-shot `expectFastRateChange` after ALR end, and pass-through of `bitrate()` (AcknowledgedBitrateEstimatorTest.kt:36-125). In Rust, substitute a mock trait implementation for `BitrateEstimator`. No wire fixture needed.

## Open questions

none
