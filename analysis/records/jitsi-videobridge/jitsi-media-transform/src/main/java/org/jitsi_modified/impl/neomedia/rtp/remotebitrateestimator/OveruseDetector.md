---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java
lang: java
loc: 203
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseEstimator.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OverUseDetectorOptions.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt]]"
---
## Purpose

Classifies the delay offset from the over-use estimator as normal, under-using, or over-using, with a time-persistence rule for over-use. It also carries an adaptive-threshold routine inherited from WebRTC. Lineage: `webrtc/modules/remote_bitrate_estimator/overuse_detector.cc` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java:25-34).

## In the system

One instance lives inside `RemoteBitrateEstimatorAbsSendTime.Detector` (RemoteBitrateEstimatorAbsSendTime.java:414-435). The caller runs `detect(estimator.getOffset(), tsDeltaMs, estimator.getNumOfDeltas(), arrivalTimeMs)` after each `OveruseEstimator.update` (RemoteBitrateEstimatorAbsSendTime.java:268-277). The returned `BandwidthUsage` drives the rate-control state machine and the early-update trigger (RemoteBitrateEstimatorAbsSendTime.java:286-296). `getState`, `getThreshold`, and the offset surface in bridge statistics (RemoteBitrateEstimatorAbsSendTime.java:384-395; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:104-108). This implements the delay-based classifier required by R-mx-003 (docs/02-media-plane.md#5).

## Behavior notes

1. The initial threshold comes from the config key `jmt.bwe.overuse-detector.initial-threshold`; the over-use time threshold comes from `jmt.bwe.overuse-detector.overusing-time-threshold` (OveruseDetector.java:50, 66; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt:21-28).
2. The adaptation rates are `kUp = 0` and `kDown = 0` (OveruseDetector.java:42-44). Therefore `updateThreshold` never moves the threshold: the product `k * (...)` is always zero. Only the clamp [6, 600] and `lastUpdateMs` bookkeeping have effect (OveruseDetector.java:184-194). The effective threshold is the configured constant. This diverges from stock libwebrtc, whose nonzero rates adapt the threshold (`unverified` — blocker: no libwebrtc mirror under `reference/` to check `overuse_detector.cc`'s kUp/kDown).
3. `detect` returns `kBwNormal` when fewer than 2 deltas exist (OveruseDetector.java:92-93).
4. The signal is `T = min(numOfDeltas, 60) * offset` (OveruseDetector.java:99).
5. Over-use branch, `T > threshold`: the first hit initializes `timeOverUsing = tsDelta / 2` (assume half the interval spent over-using); later hits add `tsDelta`; `overuseCounter` increments on every hit (OveruseDetector.java:103-117).
6. The hypothesis becomes `kBwOverusing` only when `timeOverUsing > overusingTimeThreshold` and `overuseCounter > 1` and `offset >= prevOffset` (the offset stopped worsening). The timer and counter then reset (OveruseDetector.java:118-127).
7. `T < -threshold` yields `kBwUnderusing`; the band between thresholds yields `kBwNormal`. Both reset timer and counter (OveruseDetector.java:129-142).
8. `prevOffset` stores the previous sample's offset before the new one is kept (OveruseDetector.java:95-97).
9. `updateThreshold` skips adaptation when `|modifiedOffset| > threshold + 15` ms, to ignore large latency spikes; it still refreshes `lastUpdateMs` (OveruseDetector.java:171-182, 38).
10. `detect` receives `arrivalTimeMs` as its `nowMs` (RemoteBitrateEstimatorAbsSendTime.java:274-276), so the threshold bookkeeping runs on arrival time, not system time.

## Rust design

`struct OveruseDetector { hypothesis: BandwidthUsage, threshold: f64, prev_offset: f64, time_over_using: Option<f64>, overuse_counter: i32, last_update_ms: Option<i64> }`. The `-1` sentinels become `Option`s (OveruseDetector.java:46, 56).

- `fn detect(&mut self, offset: f64, ts_delta: f64, num_of_deltas: u32, now_ms: i64) -> BandwidthUsage` ports facts 3-10 exactly.
- Keep `k_up` and `k_down` as named constants with value 0.0 and keep the adaptation formula intact (fact 2). A constant threshold is the observable behavior; keeping the formula documents why and allows future config.
- Read both thresholds from the same config keys as upstream (fact 1).
- The `utilization_hypothesis` time-series point becomes a `tracing` trace event (OveruseDetector.java:144-154).
- Expose `state()` and `threshold()` for the stats path of the caller.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per message: zero; scalar state only (OveruseDetector.java:36-58).
2. Copies: none.
3. Locks: none inside; the caller's monitor covers it (RemoteBitrateEstimatorAbsSendTime.java:200).
4. Syscalls: none.
5. At 10x scale: `detect` runs once per completed timestamp group, not per packet (RemoteBitrateEstimatorAbsSendTime.java:263-277). A handful of float comparisons. Nothing breaks first.
6. Techniques: none applies; no data-path technique fits scalar classification.

## Tests and fixtures

No upstream test covers this class (verified by grep of the test tree — no reference in jitsi-media-transform/src/test); `tests_to_port` is empty for that reason. The port must add golden tests: fewer than 2 deltas returns normal; a sustained rising offset crosses `overusingTimeThreshold` after 2+ hits and only while `offset >= prevOffset`; a negative `T` yields under-using; the threshold never leaves the configured value nor the [6, 600] clamp (fact 2). Pure logic; no wire fixture.

## Open questions

1. The shipped defaults of the two config keys (fact 1) are defined outside this path. resolved: `initial-threshold = 25.0` and `overusing-time-threshold = 100.0` (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:42-44).
2. Whether the zeroed `kUp`/`kDown` (fact 2) was deliberate tuning or an upstream copy lag; until then port the zeros for behavior parity. blocked: needs libwebrtc git history for `overuse_detector.cc` — no libwebrtc checkout under `reference/` (reference/webrtc is webrtc-rs).
