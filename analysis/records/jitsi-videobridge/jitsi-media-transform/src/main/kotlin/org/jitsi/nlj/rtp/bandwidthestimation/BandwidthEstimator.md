---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt
lang: kt
loc: 353
kind: source
priority: 0
target: bridge
subsystem: media.estimation
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, REMB]
rust_crates: [tracing, serde_json]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
---

## Purpose

The abstract facade of the legacy (pre-GoogCC2) bandwidth estimation family. It fixes the input contract (packet arrival, packet loss, feedback batch completion, RTT), the query surface (current estimate, statistics, reset), and the listener machinery that publishes estimate changes. All estimation math lives in subclasses and their helpers; this class only defines the protocol and the reporting.

## In the system

The only subclass is `GoogleCcEstimator` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:32-33). Two drivers feed it. Send side: `ClassicTransportCcEngine` owns one instance and calls `onRttUpdate`, `processPacketLoss`, `processPacketArrival`, `feedbackComplete`, `getStats`, and forwards its bandwidth listeners into `addListener` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:98, 132, 161, 183, 237, 240-242). Receive side: `RemoteBandwidthEstimator` (the REMB path for legacy senders, docs/02-media-plane.md:166) drives arrival plus `feedbackComplete`, reads `getCurrentBw` to build REMB packets, and feeds RTT, reporting no loss so only the delay-based part is exercised (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt:64-67, 109-117, 130-134, 147). Estimate changes reach the allocator through `TransportCcEngine.BandwidthListener` subscribers (R-mx-004, docs/02-media-plane.md:167). `StatisticsSnapshot` flows into endpoint stats JSON (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:359; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt:32). This file is the seam of R-mx-003 for the classic engine.

## Behavior notes

1. The constructor stores a `DiagnosticContext` and creates one per-class `TimeSeriesLogger` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt:43-50).
2. Abstract knobs: `algorithmName`, `initBw`, `minBw`, `maxBw` (BandwidthEstimator.kt:52-62). Values come from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]].
3. Arrival contract (KDoc): `processPacketArrival` is called at most once per `seq` value (up to cycles); it may be called after `processPacketLoss` for the same seq (that case passes `previouslyReportedLost = true`); if feedback was lost, neither call happens; the `now`/`sendTime`/`recvTime` clocks need not relate to each other but must be internally consistent across calls; all reports from one feedback message share one `now`, and `feedbackComplete(now)` ends the batch (BandwidthEstimator.kt:66-92).
4. `processPacketArrival` emits a `bwe_packet_arrival` time-series point only when trace is enabled, then delegates to the abstract `doProcessPacketArrival`; `ecn` defaults to 0 and `previouslyReportedLost` to false (BandwidthEstimator.kt:93-120).
5. `processPacketLoss`, `feedbackComplete`, and `onRttUpdate` follow the same guarded-log-then-delegate pattern (`bwe_packet_loss`, `bwe_feedback_complete`, `bwe_rtt`) (BandwidthEstimator.kt:149-160, 175-182, 194-202).
6. Abstract query surface: `getCurrentBw(now)`, `getStats(now)` (default argument reads the system UTC clock), and `reset()` (BandwidthEstimator.kt:211-224).
7. Listener state: a `LinkedList` of listeners, `curBandwidth` initialized to the sentinel -1 bps, `lastBweLogTime = NEVER`, and `minBweLogInterval = 500 ms` (BandwidthEstimator.kt:226-230).
8. `reportBandwidthEstimate(now, newValue)` is `@Synchronized`: it rate-limits the `bwe_estimate` trace point (log when the value changed or 500 ms elapsed), returns without notifying when the value is unchanged, and otherwise invokes every listener and stores the new value (BandwidthEstimator.kt:236-257). Subclasses call it to publish.
9. `addListener`/`removeListener` are `@Synchronized` (BandwidthEstimator.kt:263-275).
10. `StatisticsSnapshot` is a string-keyed map with typed adders; `addNumber` promotes integral types to `Long` and floating types to `Double`, dropping anything else (BandwidthEstimator.kt:280-314). `toJson` writes `Bandwidth` as its `bps` long and unknown values as `toString` (BandwidthEstimator.kt:340-352).

## Rust design

`trait BandwidthEstimator` in the `bridge` crate with the five input hooks (`process_packet_arrival`, `process_packet_loss`, `feedback_complete`, `on_rtt_update`, plus `get_current_bw`, `get_stats`, `reset`). Synchronous; called from the sender task or the receive pipeline, never awaited. Keep the template-method logging as a shared helper gated by a `tracing` enabled check, emitting the same event names (`bwe_packet_arrival`, `bwe_packet_loss`, `bwe_feedback_complete`, `bwe_rtt`, `bwe_estimate`) with the same field names so time-series tooling keeps working.

Ownership: the estimator is owned by its engine, the engine by the sender task (R-mx-006). The listener list becomes `Vec<Box<dyn BandwidthListener>>` behind `&mut self`; no mutex. The -1 bps sentinel becomes `Option<Bandwidth>`. The one now-per-feedback-batch contract of fact 3 becomes a documented invariant on `process_packet_arrival`; keep the plain signatures rather than a batch struct, because both drivers already deliver batches sequentially (ClassicTransportCcEngine.kt:161-183).

`StatisticsSnapshot`: keep a map-shaped design (`BTreeMap<String, StatValue>` with `StatValue::{Long, Double, Bool, Str, Bandwidth}`) rather than one struct per algorithm, because algorithms add arbitrary keys (GoogleCcEstimator.kt:104-121) and the JSON keys feed diagnostics parity. Serialize with the exact promotion rules of facts 10.

Clock handling: parameters stay `std::time::Instant`-like timestamps; subclasses that need epoch millis truncate at their boundary, as upstream does (GoogleCcEstimator.kt:77-84). Errors: none of these APIs fail; port them as infallible.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) per feedback report, not per packet; zero allocations when trace is off (all point construction is guarded, BandwidthEstimator.kt:102-117, 150-157, 176-179, 195-199, 238-248). (2) no media data passes through this class. (3) upstream takes the monitor on every `reportBandwidthEstimate` and every listener mutation (BandwidthEstimator.kt:236, 263, 272); the port's single-writer ownership removes it. (4) no syscalls. (5) at 10x scale the dominant cost is the estimator math in the linked internal records, not this facade; with trace enabled, time-series formatting dominates. (6) S3 (ownership) applies; S6 governs the stats JSON path (per-stats-pull, not per-packet).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Task-owned listener `Vec` and `Option<Bandwidth>` instead of monitor plus sentinel | Removes one monitor acquire per estimate change and the -1 sentinel class of bugs | low | docs/10#2 S3: the estimator has exactly one owner task; the lock defends against nothing |

## Tests and fixtures

Port `BandwidthEstimationTest.kt`: it simulates senders at fixed rates against a `GoogleCcEstimator` behind this facade and asserts convergence bands (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt:182, 218). Port `RemoteBandwidthEstimatorTest.kt` for the arrival-only driver. No wire fixtures needed; all inputs are synthetic timestamps and sizes.

## Open questions

- The `getStats` default argument reads the system clock at call time (BandwidthEstimator.kt:221). Whether any caller relies on the default instead of passing `now` is unverified. Resolve by grepping `getStats(` call sites before porting; the Rust port should take `now` explicitly.
