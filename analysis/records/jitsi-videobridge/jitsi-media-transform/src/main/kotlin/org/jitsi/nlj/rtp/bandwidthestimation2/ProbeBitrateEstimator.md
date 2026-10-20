---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimator.kt
lang: kt
loc: 204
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
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
---

## Purpose

Aggregates feedback for probe packets and computes one bitrate estimate per probe cluster. It is a Kotlin port of libwebrtc `probe_bitrate_estimator` (Chromium 138, branch-heads/7204) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimator.kt:35-40). A cluster is the packet burst that `BitrateProber` sent at a target rate; this class checks that the received subset is large enough and derives the achievable rate from send and receive intervals.

## In the system

Part of the `GoogleCc2` stack (docs/02-media-plane.md#5 item 3; docs/07-rust-port-architecture.md#3.3 `bridge::bwe`). `GoogCcNetworkController` owns the only instance (GoogCcNetworkController.kt:89, 709). In `onTransportPacketsFeedback` it feeds every feedback packet whose `pacingInfo.probeClusterId != kNotAProbe` to `handleProbeAndEstimateBitrate`, then latches the last result with `fetchAndResetLastEstimatedBitrate` (GoogCcNetworkController.kt:381-388). The latched value becomes `probeBitrate`, which gates probe continuation and caps the delay-based estimate (GoogCcNetworkController.kt:388-400). Probe packets originate from `BitrateProber` via `PacedPacketInfo` (NetworkTypes.kt:101-113).

## Behavior notes

1. Clusters are keyed by `probeClusterId` in a map; clusters with no activity for more than `kMaxClusterHistory = 1 s` after their last receive are erased on each call (jitsi-videobridge:.../bandwidthestimation2/ProbeBitrateEstimator.kt:48, 56-58, 154-158, 196).
2. Each packet updates the cluster's first/last send times, first/last receive times, total size, and count. The last-send packet size and first-receive packet size are tracked separately (ProbeBitrateEstimator.kt:60-75).
3. The caller must pass only probe packets; a non-probe packet trips a `check` (ProbeBitrateEstimator.kt:52-54). Min-probe and min-byte targets must be positive (ProbeBitrateEstimator.kt:77-78).
4. No estimate until the cluster received at least 80 percent of the requested probe count and 80 percent of the requested bytes (`kMinReceivedProbesRatio`, `kMinReceivedBytesRatio`) (ProbeBitrateEstimator.kt:80-86, 172-178).
5. Both send and receive intervals must be positive and at most `kMaxProbeInterval = 1 s`, else the probe is rejected (ProbeBitrateEstimator.kt:88-100, 200).
6. Send rate excludes the size of the last sent packet (the interval does not cover its transmission time); receive rate excludes the size of the first received packet. Both subtractions are checked against underflow (ProbeBitrateEstimator.kt:101-113).
7. A receive/send rate ratio above `kMaxValidRatio = 2.0` rejects the probe as measurement noise (ProbeBitrateEstimator.kt:115-124, 181).
8. The result is `min(sendRate, receiveRate)`. When the receive rate is below `kMinRatioForUnsaturatedLink = 0.9` times the send rate, the link looked saturated, and the result is lowered to `kTargetUtilizationFraction = 0.95` of the receive rate (ProbeBitrateEstimator.kt:131-138, 183-191).
9. A successful estimate is stored and returned; the same value is returned on every later call until `fetchAndResetLastEstimatedBitrate` clears it (ProbeBitrateEstimator.kt:139-152).

## Rust design

`struct ProbeBitrateEstimator { clusters: HashMap<i32, AggregatedCluster>, estimated_data_rate: Option<Bandwidth> }`, pure and synchronous in `bridge::bwe`. `AggregatedCluster` ports field-for-field with `Option`-like sentinels kept as `Instant` min/max helpers to preserve arithmetic. The `TreeMap` ordering is unused (point lookups plus a time-based sweep), so a `HashMap` plus the same sweep predicate is behavior-identical. The `check` calls become `debug_assert!` plus an input filter at the caller, matching fact 3. Time-series logging maps to lazy `tracing` fields.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs only for feedback packets that belong to a probe cluster (caller pre-filters, GoogCcNetworkController.kt:381-383). Allocations: one map entry per cluster, at most a handful live. Copies: none. Locks/syscalls: none. At 10x scale: clusters are erased after 1 s of inactivity, so memory stays flat. Mostly "none applies".

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| HashMap with the same 1 s sweep instead of an ordered map | Marginal CPU; simpler ownership | low | Ordering is never observed (ProbeBitrateEstimator.kt:48, 154-158); hashing a couple of keys beats tree balancing (docs/10#5 item 6) |

## Tests and fixtures

Port `ProbeBitrateEstimatorTest.kt`. It is pure logic over synthetic `PacketResult`s with `PacedPacketInfo` fields; no wire fixture is needed for acceptance (`fixtures_needed` empty). The test must pin facts 4-8, since probe behavior drives initial ramp-up seen by clients.

## Open questions

- Whether `GoogCcNetworkController` ever feeds CCFB (RFC 8888) packets to this estimator the way TWCC packets go in; only the TWCC path was observed (GoogCcNetworkController.kt:381-383). Resolve when the `GoogCcNetworkController` record is written.
