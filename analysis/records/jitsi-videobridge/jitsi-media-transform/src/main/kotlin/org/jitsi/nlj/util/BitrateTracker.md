---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt
lang: kt
loc: 49
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-004]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]]"
---

## Purpose

Measures a bit rate over a sliding window in `Bandwidth`/`DataSize` units. It composes jitsi-utils `RateTracker` and adds one upstream-specific variant: the rate over the full window without ramp-up.

## In the system

`BitrateCalculator.createBitrateTracker()` and `createSmoothedBitrateTracker()` construct it with configured window and bucket sizes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:274, 283). Users include `RtpLayerDesc` (receiving bitrate per layer, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:66, 77), `OutgoingStatisticsTracker` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt:45, 47, 63), `TccGeneratorNode` (feedback-padding budget, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt:65), `PacketStreamStats` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketStreamStats.kt:33), `KeyframeCostTracker`, and the Java REMB estimator `RemoteBitrateEstimatorAbsSendTime`, which holds an `incomingBitrate` tracker (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java:141, 170). These rates feed forwarding and allocation decisions (R-mx-004).

## Behavior notes

1. Construction takes `windowSize`, `bucketSize` (default 1 ms), and a `Clock`; it wraps a jitsi-utils `RateTracker(windowSize, bucketSize, clock)` by composition so callers see `DataSize`/`Bandwidth` types (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt:23-30).
2. `update(dataSize, now)` adds the size in bits at time `now`; `now` defaults to the clock (BitrateTracker.kt:47).
3. `getRate`/`getRateBps` return the `RateTracker` rate; `rate` is the property form (BitrateTracker.kt:31-34, 45-46). `getAccumulatedSize` returns the windowed sum in bits (BitrateTracker.kt:48).
4. `getRateOverFullWindow` divides the accumulated size by the full window, with no ramp-up (BitrateTracker.kt:43). The upstream comment states why it exists: `getRate` divides by time since the stream resumed after idle, which inflates a burst after an idle period; the full-window rate under-states just-started streams, which is the safer direction when deciding whether a stream can be forwarded (BitrateTracker.kt:36-42).
5. Verified behavior of the wrapped `RateTracker` from the test: a 500 kbit single burst at window 5 s reads 5 mbps through `getRate` after 100 ms, 100 kbps through `getRateOverFullWindow`; both agree at 100 kbps once the window fills; the value decays to 0 after the burst ages out (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt:27-53).
6. `RtpLayerDesc` reads the smoothed tracker through `getRateOverFullWindow` (RtpLayerDesc.kt:123).
7. The wrapped `RateTracker` lives in jitsi-utils (`org.jitsi.utils.stats.RateTracker`), which is not present in `reference/`; its internal bucket algorithm is `unverified`. Only facts 1 to 6 are verified.

## Rust design

Port as `struct BitrateTracker` in the `bridge` crate. No async, no I/O.

- Fields: `window: Duration`, `bucket: Duration`, and an internal bucketed ring implemented in Rust. Because the jitsi-utils `RateTracker` source is unavailable (fact 7), derive the algorithm from the verified observable behavior in fact 5: accumulate per-bucket byte counts over `window`, `rate = accumulated / elapsed_since_first_sample_or_window`, `rate_over_full_window = accumulated / window`. Record the reconstruction in the module docs.
- All methods take `now_ms: i64` explicitly; drop the hidden `Clock` default parameter. Callers already pass timestamps on the packet path. This keeps the struct pure and testable with a fake clock, matching the upstream test design (BitrateTrackerTest.kt:19-20).
- Keep both rate variants from facts 3 and 4 exactly. The ramp-up vs full-window distinction changes which streams get forwarded (fact 4 comment), so it is behavior, not convenience.
- Config: read the same `jmt.rtp.bitrate-calculator.*` keys during the config port so window sizes match upstream deployments (BitrateCalculator.kt:244-283).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per update: one object boxed into the wrapped `RateTracker` per update is `unverified`; the Rust port is a fixed array of buckets updated in place, so zero allocations per update.
2. Copies: none; only counters move.
3. Locks: none; the class is single-threaded by construction.
4. Syscalls: none. The clock is injected.
5. At 10x scale: memory per tracker is `window / bucket` slots; with the TCC padding tracker at 1 s / 10 ms that is 100 slots (TccGeneratorNode.kt:65). Each endpoint owns a handful of trackers. Nothing breaks first.
6. Technique: none of docs/10 sections 2 to 4 applies directly; the one accepted item below is the S1 discipline (fixed storage, no per-update allocation) applied to a stats path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed bucket array, update in place | Removes any per-update allocation on a per-packet stats path | low | A rate tracker runs once per packet; fixed-shape state belongs in preallocated storage (docs/10#2 S1) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BitrateTrackerTest.kt` (57 loc) with an injected fake clock. It is the acceptance test for the reconstructed `RateTracker` semantics of fact 5. No fixtures.

## Open questions

- The precise bucket-aging and window-restart rules inside jitsi-utils `RateTracker` are `unverified` (fact 7). Resolve by fetching the jitsi-utils source into a research note before M3, or by property-testing the Rust tracker against a stock bridge's reported rates in the interop harness.
