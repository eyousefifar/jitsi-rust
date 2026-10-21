---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt
lang: kt
loc: 146
kind: source
priority: 0
target: bridge
subsystem: media.estimation
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, REMB]
rust_crates: [tracing]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/config/SendSideBandwidthEstimationConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt]]"
---

## Purpose

The classic "Google CC" bandwidth estimator: glue that combines the delay-based `RemoteBitrateEstimatorAbsSendTime` with the loss-based `SendSideBandwidthEstimation` behind the `BandwidthEstimator` facade. It owns no estimation math itself; it routes every facade call to the right component and publishes the loss-based estimate. This record covers the glue only; the internals are already recorded and are not re-derived here.

## In the system

Constructed in two places. Send side: `RtpSenderImpl` builds it inside `ClassicTransportCcEngine` when `BandwidthEstimatorConfig.engine` is `GoogleCc` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:121-124), implementing docs/02-media-plane.md:161-169. Receive side: `RemoteBandwidthEstimator` lazily builds one for the REMB path and never reports loss, so only the delay-based part runs there; its estimate becomes the REMB the bridge sends to legacy senders (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt:64-67, 109-117, 130-134; docs/02-media-plane.md:166). Components: delay-based part [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]], loss-based part [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java]]. Its companion-object defaults feed `BitrateCalculator` window/bucket choices and the jvb initial-ignore-BWE period (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:235, 251; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt:127).

## Behavior notes

1. Extends `BandwidthEstimator`; `algorithmName` is the string "Google CC" (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:32-34).
2. `initBw` comes from config; `minBw` and `maxBw` are observable properties whose setters push the new bounds into both components: a min change calls `setMinBitrate` on the delay part and `setMinMaxBitrate` on the loss part; a max change calls only `setMinMaxBitrate` (GoogleCcEstimator.kt:36-47).
3. Composition: `RemoteBitrateEstimatorAbsSendTime` (min applied at construction) and `SendSideBandwidthEstimation` (constructed with `initBw` and min/max applied) (GoogleCcEstimator.kt:54-64).
4. `doProcessPacketArrival` feeds the delay part only when both `sendTime` and `recvTime` are known, converting all timestamps to epoch milliseconds and the size to bytes; every arrival also pushes the delay part's latest estimate into the loss part via `updateReceiverEstimate` and reports the arrival with `previouslyReportedLost` (GoogleCcEstimator.kt:66-85).
5. `doProcessPacketLoss` reports the loss to the loss part only; the delay part never learns about losses (GoogleCcEstimator.kt:87-89).
6. `doFeedbackComplete` runs the loss part's `updateEstimate(now)` and then publishes `sendSideBandwidthEstimation.latestEstimate` through `reportBandwidthEstimate`; an upstream TODO asks whether `updateEstimate` should be rate-limited (GoogleCcEstimator.kt:91-95).
7. `doRttUpdate` forwards to both components (GoogleCcEstimator.kt:97-100). `getCurrentBw` returns the loss part's `latestEstimate` (GoogleCcEstimator.kt:102).
8. `getStats` adds, when available: the delay part's offset, threshold, and hypothesis; `latestREMB`; `latestFractionLoss / 256.0`; and it updates the loss part's statistics before reading `lossDegradedMs`, `lossFreeMs`, `lossLimitedMs` (GoogleCcEstimator.kt:104-121).
9. `reset()` re-reads all three config values, resets both components with `initBw`, and re-applies min/max; the explicit `setMinMaxBitrate` at the end is redundant because assigning `minBw` already fired the observable propagation of fact 2 (GoogleCcEstimator.kt:123-132).
10. Companion defaults for the classic engine: `jmt.bwe.estimator.GoogleCc.default-window-size = 5 seconds`, `default-bucket-size = 100 ms`, `default-initial-ignore-bwe-period = 10 seconds` (GoogleCcEstimator.kt:134-145; jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:13-16).

## Rust design

`struct GoogleCcEstimator` implementing the `BandwidthEstimator` trait of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt]]. Fields: `abs_send_time: RemoteBitrateEstimatorAbsSendTime`, `ssbe: SendSideBandwidthEstimation`, plus the three bounds from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]]. The observable setters become explicit `set_min_bw`/`set_max_bw` methods with the same push-into-both-components order of fact 2; `reset` reuses them, which also makes fact 9's redundant call disappear without changing behavior.

Faithful details that matter: truncate `Instant`s to epoch milliseconds exactly where upstream does (facts 4 and 6, GoogleCcEstimator.kt:77-84, 93) because both components' numerics are defined over milliseconds; feed the delay part only when both timestamps exist (fact 4); publish only the loss-based estimate (fact 6). Statistics keys stay identical for diagnostics parity (fact 8). The component ports are specified in their own records; nothing here duplicates them.

Error handling: none of the glue calls can fail; keep them infallible. Logging inherits the facade's guarded time-series helper.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) per feedback report, not per packet; the glue allocates nothing (pure delegation, GoogleCcEstimator.kt:66-100). (2) no media bytes touched. (3) the only lock is the base class's `reportBandwidthEstimate` monitor, once per feedback batch (BandwidthEstimator.kt:236-257). (4) no syscalls. (5) at 10x scale the cost is inside the two components; see their records. (6) none applies to this file; the applicable ideas live in the delay-part and loss-part records.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | delegation-only glue at feedback-message rate; every real cost is owned by the linked component records (docs/10#5 item 6) |

## Tests and fixtures

Port `BandwidthEstimationTest.kt`: it drives this class end to end (a `FixedRateSender` simulation against a `GoogleCcEstimator`, jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt:49, 218) and is the acceptance gate for the glue ordering of facts 4-6. Port `RemoteBandwidthEstimatorTest.kt` for the arrival-only (REMB) mode. No wire fixtures; inputs are synthetic.

## Open questions

- Fact 6's TODO (rate-limiting `updateEstimate`) is an upstream wish, not implemented behavior. The port must match the un-rate-limited behavior. Confirm no upstream branch implements it by re-checking the class at port time.
