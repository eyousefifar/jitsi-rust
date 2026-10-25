---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt
lang: kt
loc: 250
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: [tracing]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweUnittestHelper.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/InterArrivalDelta.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayIncreaseDetectorInterface.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
---
## Purpose

The delay-based core of GoogCC2: for each transport-cc feedback report it feeds send/receive time deltas through `InterArrivalDelta` into a trendline detector, then drives its own `AimdRateControl` (send-side mode) with the detector's bandwidth-usage state, the acknowledged bitrate, and any probe result. It is the component that satisfies the "at least one delay-based estimator" clause of R-mx-003 (docs/02-media-plane.md#5). Port of WebRTC `delay_based_bwe.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt:32-38).

## In the system

`GoogCcNetworkController` owns the only instance (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt:710-712) and rebuilds it on network-route change (GoogCcNetworkController.kt:90). Per feedback report the controller calls `incomingPacketFeedbackVector(report, acknowledgedBitrate, probeBitrate, inAlr)` (GoogCcNetworkController.kt:407-412) and forwards the result into `SendSideBandwidthEstimation` (GoogCcNetworkController.kt:414-427). Constraint plumbing: `setStartBitrate` and `setMinBitrate` (GoogCcNetworkController.kt:264-266, 711), RTT via `onRttUpdate` (GoogCcNetworkController.kt:166, 338). Statistics read `rateControl.rateControlState`, `linkCapacity`, and the trendline detector directly (GoogCcNetworkController.kt:663, 678-682). This is the R-mx-004 producer side: its target feeds the loss-based estimate the allocator consumes.

## Behavior notes

1. Composition: a nullable `InterArrivalDelta`, a `delayDetector: DelayIncreaseDetectorInterface` bound to `TrendlineEstimator` at construction (the type is fixed here, not injected), `rateControl = AimdRateControl(sendSide = true)`, `lastSeenPacket`, `prevBitrate`, `prevState` (DelayBasedBwe.kt:45-54).
2. `incomingPacketFeedbackVector` sorts the report by receive time; an empty vector logs "Very late feedback received" and returns an empty `Result` (DelayBasedBwe.kt:63-70).
3. Per-packet loop calls `incomingPacketFeedback`; `recoveredFromOveruse` is set when the detector transitions `kBwUnderusing` to `kBwNormal` across consecutive packets within the vector (DelayBasedBwe.kt:73-86).
4. If the vector produced no processed packets (`delayedFeedback`), return an empty `Result` without touching the rate control (DelayBasedBwe.kt:73, 88-92).
5. Before estimating, `rateControl.inAlr = inAlr` (DelayBasedBwe.kt:94).
6. `incomingPacketFeedback` (private): if `lastSeenPacket` is NEVER or older than `kStreamTimeOut = 2 s`, re-create `InterArrivalDelta(kSendTimeGroupLength = 5 ms)`; then compute deltas and feed the detector with millisecond-converted values; the `computed` flag passes through so the detector can skip incomplete samples (DelayBasedBwe.kt:106-129, 236-239; TrendlineEstimator.kt:139-141).
7. `maybeUpdateEstimate` decision table: (a) detector overusing and acked bitrate present and `timeToReduceFurther` → `updateEstimate`; (b) detector overusing, no acked bitrate, valid estimate and `initialTimeToReduceFurther` → halve the estimate via `setEstimate(latest/2)`; (c) detector not overusing and a probe bitrate exists → adopt it via `setEstimate(probe)` and mark `probe = true`; (d) otherwise → `updateEstimate` (DelayBasedBwe.kt:136-178).
8. `updateEstimate` builds `RateControlInput(detector.state(), ackedBitrate)`, calls `rateControl.update`, and returns null unless the estimate is valid (DelayBasedBwe.kt:201-209).
9. Every `Result` carries the detector state; time-series logging fires only when the bitrate or the detector state changed (DelayBasedBwe.kt:179-198).
10. `triggerOveruse` feeds a direct over-use input with optional link capacity (DelayBasedBwe.kt:131-134). No main-tree caller exists (grep of main sources); it is test/parity surface.
11. Pass-through helpers: `onRttUpdate` sets `rateControl.rtt`, `setStartBitrate`/`setMinBitrate`, `getExpectedBwePeriod`, `latestEstimate` (null until valid), `lastEstimate`/`lastState` return the logged previous values (DelayBasedBwe.kt:211-234).
12. WebRTC APIs unused by Chrome are removed, and UMA histogram recording is skipped (DelayBasedBwe.kt:36-38, 50, 72).

## Rust design

`struct DelayBasedBwe { inter_arrival_delta: Option<InterArrivalDelta>, delay_detector: TrendlineEstimator, rate_control: AimdRateControl, last_seen_packet: Option<Instant>, prev_bitrate: Bandwidth, prev_state: BandwidthUsage }` in `bridge::bwe` (docs/07 section 3.3). Keep the detector as the concrete `TrendlineEstimator`; do not generalize to a trait object, because the controller statistics downcast to it too (GoogCcNetworkController.kt:663). `incoming_packet_feedback_vector(&mut self, report: &TransportPacketsFeedback, acked: Option<Bandwidth>, probe: Option<Bandwidth>, in_alr: bool) -> Result_` returns a small struct `BweResult { updated, probe, target_bitrate, recovered_from_overuse, delay_detector_state }` by value. The `NEVER` sentinel becomes `Option<Instant>`. `trigger_overuse` stays as a public method for parity. Tracing replaces the time-series logger with lazy field evaluation. No async and no locks: the struct lives on the endpoint BWE task with the controller.

Error handling: upstream has none here beyond the empty-vector warn; the port returns the same empty result and logs at warn level (fact 2).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs once per transport-cc feedback report, then once per acknowledged packet inside the loop. Allocations per report: the receive-time sorted list from `sortedByReceiveTime()` (NetworkTypes.kt:199) plus `PacketResult.copy()` inside `TrendlineEstimator` consumption (its record covers that); inside this file, none. Copies: the packet structs are shared by reference. Locks: none. Syscalls: none. At 10x scale (100 endpoints, ~40 feedback messages/s each), the sort and the per-packet detector update dominate; the first bottleneck is the sort allocation, not the math.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Sort the feedback view once in the controller and hand the same slice to the acknowledged estimator, the probe scan, and this class | Removes two filter+sort allocations per feedback report per endpoint (GoogCcNetworkController.kt:377, 380; NetworkTypes.kt:199) | low | Checklist item 1: per-message allocation multiplied by endpoints; identical inputs, so behavior is unchanged |

## Tests and fixtures

Port `DelayBasedBweTest.kt` and `DelayBasedBweUnittestHelper.kt` together: the helper builds the fake stream generator and observer the cases rely on (helper lines 41-60 and onward). Coverage: probe detection including faster/slower arrival and non-paced packets (test lines 42-137), expected BWE period (139-147), initial behavior and result initialization (149-158), rate increase with reordering and RTP timestamps (159-168), capacity-drop variants including wraparound (169-188), timestamp grouping (189-193), short and long timeouts with wraparound (194-210), and initial overuse (211-216). Pure logic against synthetic feedback; no wire fixture needed. `GoogCcNetworkControllerTest.kt` adds integration coverage once that record's port lands.

## Open questions

1. `triggerOveruse` has no main-tree caller. Whether Jitsi intended it for a future loss-triggered path or kept it only to mirror the WebRTC API; keeping it is free. resolved: keep for parity — it mirrors WebRTC's `DelayBasedBwe::TriggerOveruse` (the class is a straight port of delay_based_bwe), and no GoogCC2 path calls it (grep); the Rust port can keep it behind the same API or drop it with zero behavior change — parity choice: keep.
2. Fact 6 resets `InterArrivalDelta` after a 2 s gap using feedback time, not send time. Whether WebRTC at the pinned revision matches exactly. blocked: needs a diff against `delay_based_bwe.cc` in branch-heads/7204 — no libwebrtc checkout under `reference/` (reference/webrtc is webrtc-rs).
