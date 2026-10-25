---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java
lang: java
loc: 463
kind: source
priority: 0
target: bridge
subsystem: media.estimation
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [REMB, abs-send-time]
rust_crates: [tracing]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/InterArrival.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseEstimator.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlInput.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateObserver.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/config/OveruseDetectorConfig.kt]]"
---
## Purpose

The delay-based half of the classic `GoogleCc` bandwidth estimator. It is a Java port of the webrtc.org `abs_send_time` remote bitrate estimator pinned to commit `23fbd2aa` of 2017-06-26 (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java:27-33). Per packet it computes inter-arrival deltas from the `abs-send-time` header extension, runs the Kalman-filter overuse estimator and detector, and updates an AIMD rate controller. Callers poll it for the latest estimate.

## In the system

docs/02-media-plane.md#5 makes this code the `GoogleCc` engine choice next to GoogCC2, and R-mx-003 requires a delay-based estimator (docs/02-media-plane.md:161-169). The only constructor call is in `GoogleCcEstimator`, which owns it as the delay-based part and feeds its `latestEstimate` into `SendSideBandwidthEstimation.updateReceiverEstimate` on every arrival (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:54-56, 76-84).

`GoogleCcEstimator` runs in two contexts. First, the receive-pipeline node `RemoteBandwidthEstimator` creates it lazily and calls `processPacketArrival` plus `feedbackComplete` for every packet that carries `abs-send-time`, only when REMB is signaled and TCC is not; the resulting estimate is sent to the sender in a REMB packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt:56-67, 80-88, 102-121, 130-144; node wired in jitsi-videobridge:.../RtpReceiverImpl.kt:116, 229). This is the "REMB toward sender" line of docs/02-media-plane.md#4.1 (docs/02-media-plane.md:107). Second, `RtpSenderImpl` builds a `ClassicTransportCcEngine` around a `GoogleCcEstimator` so TCC feedback drives the same estimator (jitsi-videobridge:.../RtpSenderImpl.kt:124; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:96-98, 132, 161, 183). All methods are `synchronized`; the comment on `setMinBitrate` says config and network threads both call it (RemoteBitrateEstimatorAbsSendTime.java:374-379). The internals (`AimdRateControl`, `InterArrival`, `OveruseEstimator`, `OveruseDetector`) have their own records; this one does not re-derive them.

## Behavior notes

1. Fixed points: bitrate window 1000 ms, default min bitrate 30000 bps, stream timeout 2000 ms (RemoteBitrateEstimatorAbsSendTime.java:39-43).
2. Timestamp math: `abs-send-time` is 24-bit 6.18 fixed point; it is shifted left 8 into a 32-bit 6.26 value so `InterArrival` wrap arithmetic works (RemoteBitrateEstimatorAbsSendTime.java:53-64, 207-210). A timestamp group is 5 ms; the group length in ticks and the ms-per-tick rate are precomputed constants (RemoteBitrateEstimatorAbsSendTime.java:71-92).
3. Per-packet allocations are deliberately avoided: a reused `long[3]` for deltas and a reused `RateControlInput` field, both to escape GC on `incomingPacketInfo` (RemoteBitrateEstimatorAbsSendTime.java:94-109, 252-256, 304-308).
4. The detector triple (`InterArrival`, `OveruseEstimator`, `OveruseDetector`) is created lazily on the first packet, with default `OverUseDetectorOptions` and burst grouping enabled (RemoteBitrateEstimatorAbsSendTime.java:258-261, 426-435).
5. Incoming-bitrate window logic: if the 1000 ms `BitrateTracker` rate is non-zero mark it initialized; if it was initialized and the rate fell to zero, replace the tracker with a fresh one so the window only holds new data; then record the packet's payload size (RemoteBitrateEstimatorAbsSendTime.java:225-240; tracker in jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt:34, 47).
6. `firstPacketTimeMs` is set once for probing and never reset by timeouts; `checkTimeouts` nulls the detector when no packet arrived for 2000 ms (RemoteBitrateEstimatorAbsSendTime.java:242-245, 320-334).
7. Per packet, when `computeDeltas` yields a delta group: convert the timestamp delta to ms, feed `OveruseEstimator.update` (time delta, ts delta, size delta, current detector state), then `OveruseDetector.detect` with the estimator offset, ts delta, and number of deltas (RemoteBitrateEstimatorAbsSendTime.java:263-277).
8. An estimate update is triggered periodically (elapsed > `remoteRate.getFeedBackInterval()`) or immediately when the detector is overusing, the incoming rate is positive, and `AimdRateControl.isTimeToReduceFurther` says so (RemoteBitrateEstimatorAbsSendTime.java:279-296).
9. On update, fill the reused `RateControlInput` with detector state, incoming bitrate, and noise variance; call `remoteRate.update` then `updateBandwidthEstimate`; the update only counts if the AIMD estimate is valid; `lastUpdateMs` advances only then (RemoteBitrateEstimatorAbsSendTime.java:298-316).
10. `getLatestEstimate` returns -1 when the AIMD estimate is invalid, 0 when the detector was torn down by timeout, otherwise the AIMD value (RemoteBitrateEstimatorAbsSendTime.java:351-367). The -1/0 sentinel is wire-relevant: `GoogleCcEstimator` passes it straight into `updateReceiverEstimate`, where non-positive values stop acting as a cap (GoogleCcEstimator.kt:83; jitsi-videobridge:.../SendSideBandwidthEstimation.java:280-283).
11. `onRttUpdate` forwards the average RTT to `remoteRate.setRtt` (RemoteBitrateEstimatorAbsSendTime.java:339-349). RTT reaches it from `RtpReceiverImpl.onRttUpdate` (jitsi-videobridge:.../RtpReceiverImpl.kt:356) and `ClassicTransportCcEngine.onRttUpdate` (ClassicTransportCcEngine.kt:96-98).
12. `setMinBitrate` forwards to the AIMD controller (RemoteBitrateEstimatorAbsSendTime.java:374-379). `reset()` restores construction state and drops the detector (RemoteBitrateEstimatorAbsSendTime.java:180-190).
13. `convertMsTo24Bits(ms)` is `((ms << 18) + 500) / 1000` masked to 24 bits — rounding half up (RemoteBitrateEstimatorAbsSendTime.java:443-446).
14. `getStatistics` is a Jitsi local addition returning offset, adaptive threshold, and hypothesis, or null after a timeout (RemoteBitrateEstimatorAbsSendTime.java:382-395, 448-462). `GoogleCcEstimator.getStats` publishes these numbers (GoogleCcEstimator.kt:108-114).
15. Trace logging is gated on `timeSeriesLogger.isTraceEnabled` per packet; when off, no point object is built (RemoteBitrateEstimatorAbsSendTime.java:212-220).

## Rust design

One struct `AbsSendTimeEstimator` per estimator instance, pure synchronous logic, no I/O, no async. Fields: the AIMD controller, `Option<Detector>`, the bitrate window tracker, the timestamps, and the reused `deltas: [i64; 3]` and `input: RateControlInput` (facts 3-5). The detector triple lives in its own modules per their records; this struct composes them.

- Keep the 24-bit conversion and the 6.26 upshift exactly (facts 2, 13). Wrap arithmetic uses `u32`/`i64` with explicit masks so the `InterArrival` contract is unchanged.
- Replace the `-1`/`0` sentinels internally with `Option<i64>`, but keep the method signature `latest_estimate(&self) -> i64` returning -1 and 0 in the same cases, because the composed loss controller consumes those values as "no cap" (fact 10). Document the sentinel at the boundary.
- Concurrency: upstream synchronizes every method because config and network threads meet here (fact on `setMinBitrate`). In the port the estimator is owned by the endpoint's ordered task (R-mx-006, docs/02-media-plane.md:226-229); `set_min_bitrate` becomes a message on the same ordered queue, so no lock exists at all. This mirrors docs/09-rustdesk-transport-lessons.md's single-owner rule for per-connection state.
- Time-series logging maps to `tracing` with lazy field evaluation to keep the off path allocation-free (fact 15).
- The 1000 ms `BitrateTracker` replacement on window drain (fact 5) becomes re-initializing an inline sliding tracker; no heap type is needed. Keep the exact reset semantics.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream already reaches zero per-packet allocation on the steady path via the reused array and input object (fact 3); the only steady allocation is the fresh `BitrateTracker` after a window drain, which is rare (fact 5) — the port keeps zero. (2) No payload copies: the class reads only sizes and timestamps. (3) Every public method takes the monitor; per packet that is one acquire on the receive path (RemoteBandwidthEstimator.kt:109-117) — removed by single ownership. (4) No syscalls. (5) At 10x scale state is one small struct per endpoint; nothing grows with conference size. (6) Applicable techniques: S3 (ownership instead of locks) and S1-style reuse discipline (already upstream, kept by construction).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-owner estimator on the endpoint task; min-bitrate changes delivered as ordered messages | Removes one lock acquire/release per packet on the REMB receive path | low | Per-endpoint ordered processing already serializes all callers; the monitor defends nothing (docs/10#2 S3, R-mx-006) |
| Keep reused delta array and rate-control input as struct fields; no heap in `incoming_packet_info` | Steady-state zero allocation per packet, matching upstream intent without GC pressure | low | Fixed-shape per-packet temporaries on the hot path are pure waste (docs/10#5 item 1; upstream did this deliberately, RemoteBitrateEstimatorAbsSendTime.java:94-109) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt`: it simulates senders through a bottleneck and asserts the `GoogleCcEstimator` estimate lands within bottleneck/1.2 to bottleneck*1.2 (BandwidthEstimationTest.kt:43-203, 217-243). That test exercises this class end to end through the same composition the port keeps (facts on GoogleCcEstimator.kt:76-95). It is a pure-logic simulation test; no wire fixture is required for acceptance. Unit tests for the 24-bit conversion and the timeout path should be added in Rust.

## Open questions

1. `kDefaultMinBitrateBps = 30000` here is never read by this class; the effective minimum comes from `GoogleCcEstimator.minBw` config (GoogleCcEstimator.kt:40-43, 55). Confirm whether any legacy path still consumes the constant before deleting it. resolved: it IS consumed — `AimdRateControl.reset` is seeded with it (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java:378), so the port must keep the constant as the legacy bwe1 seed; the effective *floor* during steady state is still the GoogleCcEstimator config.
2. The exact `AimdRateControl.getFeedBackInterval` values that gate periodic updates (fact 8) live in the `AimdRateControl` record's file; this record intentionally does not duplicate them. resolved: `kMaxFeedbackIntervalMs = 1000`, `kMinFeedbackIntervalMs = 200`, with the interval clamped between them (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java:51-53, 303-313); see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.md (corpus complete).
