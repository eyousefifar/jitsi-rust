---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt
lang: kt
loc: 1169
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: [tracing]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2Test.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
---

## Purpose

Loss-based bandwidth estimator of the `GoogleCc2` stack. It is a Kotlin port of libwebrtc `loss_based_bwe_v2` (Chromium 138, tag branch-heads/7204) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt:46-51). It fits a two-parameter channel model (inherent loss, loss-limited bandwidth) to a sliding window of packet feedback by Newton's method, then emits a bounded estimate plus a state (`kIncreasing`, `kIncreaseUsingPadding`, `kDecreasing`, `kDelayBasedEstimate`) that its owner merges with the delay-based estimate. This is the largest single file of the bwe2 corpus; a detailed walkthrough lives in [LossBasedBweV2-notes.md](LossBasedBweV2-notes.md).

## In the system

docs/02-media-plane.md#5 item 3 names `LossBasedBweV2` as a component of `GoogleCc2`. docs/07-rust-port-architecture.md#3.3 puts the GoogCC estimators in the "port logic" list (`bridge::bwe`).

The only constructor is `SendSideBandwidthEstimation` (bwe2): it creates the estimator with configured min/max bitrate (jitsi-videobridge:.../bandwidthestimation2/SendSideBandwidthEstimation.kt:183-186) and replaces it on route change when `useInStartPhase` is set (SendSideBandwidthEstimation.kt:211-213). Feed path: `GoogCcNetworkController.onTransportPacketsFeedback` computes the acknowledged bitrate and the delay-based limit (GoogCcNetworkController.kt:377-421), then calls `bandwidthEstimation.updateLossBasedEstimator` (GoogCcNetworkController.kt:422-428), which forwards `packetFeedbacks`, `delayBasedLimit`, and the ALR flag (SendSideBandwidthEstimation.kt:456-468). The owner reads the result with `getLossBasedResult()` once `isReady()` (SendSideBandwidthEstimation.kt:282-287). The estimate flows to the allocator with threshold semantics (R-mx-004). `PacketResult` and `SentPacket` come from NetworkTypes.kt:118-179.

## Behavior notes

1. All tuning constants live in `Config` with libwebrtc defaults baked in; they are not exposed as Jitsi config (LossBasedBweV2.kt:50, 452-493). An invalid config disables the estimator at construction (LossBasedBweV2.kt:116-128). Validation checks each parameter range and that at least one non-trivial candidate source exists (LossBasedBweV2.kt:494-661).
2. Readiness: enabled, `lossLimitedBandwidth` initialized, and at least `minNumObservations = 3` committed observations (LossBasedBweV2.kt:140-142, 486). When not ready, `getLossBasedResult()` returns the delay-based estimate (or `INFINITY`) with state `kDelayBasedEstimate` (LossBasedBweV2.kt:149-172).
3. Observations accumulate in a partial observation until the send-time span since the last commit reaches `observationDurationLowerBound = 250.ms`; shorter batches are folded in and skipped (LossBasedBweV2.kt:1077-1133, 473). Committed observations form a ring of `observationWindowSize = 15` indexed `id % windowSize` (LossBasedBweV2.kt:1124-1126, 474).
4. Lost packets are keyed by transport sequence number in a map, so a retransmission that arrives later replaces the lost entry; committed `lostSize` sums the map values (LossBasedBweV2.kt:1082-1094, 1120-1122).
5. Sending rate per observation is `size / duration`, optionally smoothed against the previous observation with factor 0.0 (a no-op by default) (LossBasedBweV2.kt:1118-1119, 1010-1023, 475).
6. Loss model: `lossProbability = inherentLoss + (1 - inherentLoss) * (sendingRate - lossLimitedBandwidth)/sendingRate` when the sending rate exceeds the loss-limited bandwidth, clamped to [1e-6, 1 - 1e-6] (LossBasedBweV2.kt:70-90).
7. Average reported loss is byte-based by default (`useByteLossRate = true`). It weights observations by `instantUpperBoundTemporalWeightFactor^age`, skips the min-loss and max-loss observations to filter spikes, but skips nothing when the median sending rate times `medianSendingRateFactor = 2.0` is at or below the sending rate of the max-loss observation (sudden bulk send) (LossBasedBweV2.kt:699-795, 489, 492). Packet-count variant at LossBasedBweV2.kt:707-730.
8. Candidates: the current best times factors [1.02, 1.0, 0.95]; the acknowledged bitrate times `bandwidthBackoffLowerBoundFactor = 1.0` (suppressed in ALR unless a padding burst is active); the delay-based estimate when it is higher. Each candidate is clamped to `[best, candidateUpperBound]` and its inherent loss made feasible (LossBasedBweV2.kt:821-867, 797-819, 459, 480, 484). The upper bound is `maxBitrate`, or `bandwidthLimitInCurrentWindow` in loss-limited states, plus an optional ramp-up acceleration term (disabled by default, `rampupAccelerationMaxFactor = 0.0`) (LossBasedBweV2.kt:797-819, 457).
9. Each candidate runs one Newton iteration (step 0.75) on `inherentLoss`, using first and second derivatives of the temporal-weighted log-likelihood over the window (`temporalWeightFactor = 0.9^age`); a non-negative second derivative is clamped to -1e6 with an error log (LossBasedBweV2.kt:1062-1074, 869-930, 468-469, 479, 1055-1060). The best candidate maximizes log-likelihood plus a high-bandwidth bias term (LossBasedBweV2.kt:226-236, 949-1008).
10. Inherent loss is bounded to `[max(inherentLoss, 1e-3), offset + balance/bandwidth]` capped at 1.0 (LossBasedBweV2.kt:932-947, 462-466).
11. Guards on the chosen candidate: no increase while average reported loss exceeds the best candidate's inherent loss (`notIncreaseIfInherentLossLessThanAverageLoss`, default true) (LossBasedBweV2.kt:244-249, 483); within `delayedIncreaseWindow = 300.ms` after a loss-limited episode the estimate is capped at `bandwidthLimitInCurrentWindow` (LossBasedBweV2.kt:251-261, 482); an increasing loss-limited estimate is capped at `rampupFactor * acknowledgedBitrate` (1.5 normally, 1.2 while the acked rate is below 1.3x the HOLD rate), with a 1 bps nudge to leave `kDecreasing` (LossBasedBweV2.kt:263-293, 454-456).
12. Final estimate each update: `max(instantLowerBound, min(best.lossLimitedBandwidth, instantUpperBound, delayBasedEstimate))` (delay-based term drops out when infinite). With `boundBestCandidate = true` (default), if this bound is below the candidate, the estimator clamps to it and resets inherent loss to 0.0 (LossBasedBweV2.kt:296-326, 491). Instant upper bound = `instantUpperBoundBandwidthBalance(100.kbps) / (avgLoss - 0.05)` when average loss exceeds 0.05, else `maxBitrate` (LossBasedBweV2.kt:1027-1038, 477-478). Instant lower bound = `max(lowerBoundByAckedRateFactor(1.0) * acknowledgedBitrate, minBitrate)` (LossBasedBweV2.kt:1042-1053, 487).
13. State machine (LossBasedBweV2.kt:328-405): (a) HOLD: after a decrease, a hold starts at 300 ms and doubles (`holdDurationFactor = 2.0`) to at most 60 s; while active and the bounded estimate is still below the delay-based estimate, the emitted estimate is capped at the hold rate (itself floored by the instant lower bound). (b) `kIncreaseUsingPadding` (when `paddingDuration > 0`, default 2 s) or `kIncreasing` while the estimate keeps rising below delay-based and max bitrates. (c) `kDelayBasedEstimate` otherwise, which resets HOLD. (d) After each loss-limited window older than 300 ms, `bandwidthLimitInCurrentWindow = max(kCongestionControllerMinBitrate, best * maxIncreaseFactor(1.3))` (BweDefines.kt:31 defines the 5000 bps floor).
14. An unchanged estimate still counts as increasing while already in an increasing state (LossBasedBweV2.kt:1135-1146), and `kIncreaseUsingPadding` persists while within the 2 s padding duration or while the estimate still rises (LossBasedBweV2.kt:1149-1162, 490).

## Rust design

A pure, synchronous struct in `bridge::bwe`. No I/O, no async, no locks; single-owner per endpoint estimator, called from the endpoint task (docs/07-rust-port-architecture.md#4).

- `Bandwidth` and `DataSize` port as `f64`-backed newtypes with `Option`-free sentinels: upstream leans on `Bandwidth.INFINITY`/`MINUS_INFINITY` and `Instant.MIN/MAX` (LossBasedBweV2.kt:94-114). Rust mirrors this with `f64::INFINITY` in the newtype plus `Instant` helpers (`is_finite`) ported from jitsi-utils. Keep the exact clamp order of fact 12; it is observable.
- `Config` becomes a plain struct with `const` defaults equal to facts 1 and 8-13; `is_valid()` ports losslessly including warning logs (tracing).
- State: `observations: [Observation; 15]` ring with `id: i64` discriminator (the `id != -1` initialized check becomes `Option`-free via `id >= 0`), `partial: PartialObservation` whose `lostPackets: HashMap<u64, DataSize>` is cleared, not reallocated. `current_best: ChannelParameters`, plus the cached bounds and hold/padding/recovery timestamps.
- Numeric fidelity is the risk: every `coerceIn`, the `1.0e-6` clamps, the `-1.0e6` second-derivative guard, and the kilobyte-scaled derivative terms (`.kiloBytes`, LossBasedBweV2.kt:885-918) must be copied verbatim so golden tests match bit-for-bit at `f64` level.
- Error handling: upstream `check(candidates.size == bandwidths.size)` (LossBasedBweV2.kt:865) becomes a debug_assert; log-only warnings become `tracing::warn!`.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs per transport-feedback report (tens of ms), not per packet. Allocations upstream: one candidate list plus copies per update (LossBasedBweV2.kt:822-866), one fresh `PartialObservation` per committed observation (1128), one sorted list per median (408-429). Copies: no packet data. Locks: none. Syscalls: none. At 10x scale: worst case ~5 candidates x 15 observations x 2 derivative passes of `f64` math per report per endpoint — CPU noise next to SRTP. Technique S1 applies to the fixed-size buffers; nothing else does.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fixed `[Observation; 15]` ring, pre-computed weight arrays, candidate array on the stack | Zero per-update heap allocation on the feedback path | low | Sizes are compile-time constants in the default config; heap churn per report is pure waste (docs/10#2 S1) |
| Reuse the partial-observation lost map (`clear()` not new) | Removes one map allocation per 250 ms observation window | low | Same capacity is needed again immediately (LossBasedBweV2.kt:1128) |
| Median sending rate over a fixed 15-slot stack buffer | Removes list build + generic sort per committed observation (called from fact 7) | low | n <= 15; selection over a fixed array is cheaper than growable sort (LossBasedBweV2.kt:408-429) |

## Tests and fixtures

Port `LossBasedBweV2Test.kt` wholesale (worklist test item exists). It is a pure-logic unit test over synthetic `PacketResult` vectors, so no wire fixture is required for acceptance; the risk: high gate is met by this test. A second-pass integration fixture can replay a recorded lossy trace through `GoogCcNetworkController`, but the unit test is the port gate. Config defaults and the full state walkthrough for test authoring are in [LossBasedBweV2-notes.md](LossBasedBweV2-notes.md).

## Open questions

- Upstream comment "Field trial settings are settable through the API, but not currently as config options" (LossBasedBweV2.kt:50) — confirm no Jitsi config rewrites these defaults before M1; grep of jitsi-media-transform main tree found no other constructor call (verified this session), so defaults are fixed. Resolve by re-grepping when the config record for `bwe2` exists.
- `getMedianSendingRate()` is public beyond tests; only the estimator itself calls it in the main tree (verified by grep this session). Keep it private in Rust unless a consumer appears.
