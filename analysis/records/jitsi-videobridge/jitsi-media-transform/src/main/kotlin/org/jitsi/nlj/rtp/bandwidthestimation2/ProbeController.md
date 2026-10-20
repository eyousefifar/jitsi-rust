---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt
lang: kt
loc: 607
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
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeBitrateEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
---

## Purpose

Decides when the `GoogleCc2` stack should send probe clusters and at what rate. It is a Kotlin port of libwebrtc `probe_controller` (Chromium 138, branch-heads/7204), with field-trial knobs frozen at defaults (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt:35-40, 71-127). It runs a three-state machine (`kInit`, `kWaitingForProbingResult`, `kProbingComplete`) and returns lists of `ProbeClusterConfig` for the pacer. The network-state-estimate hooks of upstream are deliberately stubbed out (ProbeController.kt:161, 349-351, 424, 457-460).

## In the system

`GoogCcNetworkController` owns the only instance (GoogCcNetworkController.kt:700) and drives it from every input signal: network availability (GoogCcNetworkController.kt:65), stream-config allocation changes (118), the periodic `process` tick (130), bitrate constraints (268), transport feedback ALR-end (373-374), ALR state on big estimate drops (436-437), and each target-rate computation (534-539, which passes the loss-based state and the RTT-backoff flag as `BandwidthLimitedCause`). Returned clusters flow to `BitrateProber` through the update path, and their feedback returns via `ProbeBitrateEstimator`. `AlrDetector` supplies the ALR start/end times (ProbeController.kt:166-167, 379-389). `ProbeClusterConfig` is defined in NetworkTypes.kt:236-251. Probe behavior is the ramp-up half of R-mx-004 quality.

## Behavior notes

1. State machine: `kInit` -> `kWaitingForProbingResult` when probing starts with further probing allowed; `kProbingComplete` when done, on timeout, or on network loss. `updateState(kProbingComplete)` resets `minBitrateToProbeFurther` to infinity (jitsi-videobridge:.../bandwidthestimation2/ProbeController.kt:287-300, 511-520).
2. `setBitrates`: records start bitrate (falls back to min bitrate), clamps max to `kDefaultMaxProbingBitrate = 5000.kbps` when infinite. In `kInit` with network available it initiates exponential probing; in `kProbingComplete` it re-probes only when the new max exceeds both the old max and the current estimate (ProbeController.kt:177-219, 44-48).
3. Exponential probing starts at `3x` and `6x` the start bitrate (`firstExponentialProbeScale`, `secondExponentialProbeScale`) (ProbeController.kt:302-322, 77-78).
4. Repeated initial probing: when enabled and no allocation exists yet, probes may repeat for `repeatedInitialProbingTimePeriod = 5 s`; during that window clusters use `initialProbeDuration = 100.ms` and `initialMinProbeDelta = 20.ms`, afterwards `minProbeDuration = 15.ms` and `minProbeDelta = 2.ms` (ProbeController.kt:313-319, 83-89, 462-472, 474-490).
5. Allocation probes: on a max-total-allocated-bitrate change while in ALR and `kProbingComplete`, it probes at `1x` then `2x` the allocation (if not limited by `allocationProbeLimitByCurrentScale = 2.0x` the estimate); further probing continues only when the current estimate limited the first probe (ProbeController.kt:223-271, 109-112). A non-zero allocation also refreshes `lastAllowedRepeatedInitialProbe` (ProbeController.kt:265-267).
6. Network availability: loss during `kWaitingForProbingResult` completes probing; availability in `kInit` with a known start bitrate triggers exponential probing (ProbeController.kt:273-285).
7. `setEstimatedBitrate`: an estimate below `kBitrateDropThreshold = 0.66x` the previous estimate records a "large drop" (time plus pre-drop bitrate). While waiting for results, a further probe at `furtherExponentialProbeScale = 2.0x` fires when the measured bitrate exceeds `minBitrateToProbeFurther` (set to `furtherProbeThreshold = 0.7x` of the last cluster target) (ProbeController.kt:324-364, 53-55, 79-80, 586).
8. `requestProbe` after a drop: only while in ALR or within `kAlrEndedTimeout = 3 s` of ALR end; fires a single probe at `kProbeFractionAfterDrop = 0.85x` the pre-drop bitrate when the expected result (0.95x, `kProbeUncertainty = 0.05`) beats the estimate, the drop is younger than `kBitrateDropTimeout = 5 s`, and at least `kMinTimeBetweenAlrProbes = 5 s` passed since the last drop probe (ProbeController.kt:391-422, 53-69).
9. `process` tick: a wait older than `kMaxWaitingTimeForProbingResult = 1 s` completes probing; then, in `kProbingComplete` with a non-zero estimate, it may repeat an initial probe (3x estimate) or send an ALR probe every `alrProbingInterval = 5 s` at `alrProbeScale = 2.0x` (ProbeController.kt:492-509, 42-44, 90-92, 447-455).
10. `initiateProbing` guards: with `skipIfEstimateLargerThanFractionOfMax > 0` it can skip (0.0 default, so dead code); the probe ceiling is `maxBitrate`, further capped to `2x maxTotalAllocatedBitrate` when an allocation exists; in `kRttBasedBackOffHighRtt`, `kDelayBasedLimitedDelayIncreased`, or `kLossLimitedBwe` states no probe is sent; in `kLossLimitedBweIncreasing` the ceiling is additionally `lossLimitedProbeScale = 1.5x` the estimate. Any cluster target that reaches the ceiling stops further probing (ProbeController.kt:522-591, 120-126).
11. Cluster ids increment from 1 for the controller's lifetime (ProbeController.kt:175, 474-490).
12. `reset` restores construction state but keeps periodic-ALR config, network availability, and the last allocation (ProbeController.kt:432-445).

## Rust design

`struct ProbeController` in `bridge::bwe`, pure and synchronous; the controller has no clock and takes `Instant` arguments, which keeps it testable without timers. Port the state machine as `enum State`; keep every constant of facts 2-10 as named `const`s so a diff against libwebrtc stays possible. `ProbeControllerConfig` ports as a plain struct with the defaults of ProbeController.kt:71-127. Return `Vec<ProbeClusterConfig>` (usually 0-2 entries). `BandwidthLimitedCause` ports as an enum with exactly the five variants (ProbeController.kt:133-139). The stubbed network-state-estimate paths port as absent code, with a comment citing ProbeController.kt:161. Assertions (`assert(networkAvailable)` etc., ProbeController.kt:303-305) become `debug_assert!`. Logging goes to `tracing` with lazy field formatting.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs per controller signal (feedback, ~100 ms process tick, config changes) — not per packet. Allocations upstream: a fresh empty `MutableList` per call even when nothing is probed (every return path, e.g. ProbeController.kt:218, 271, 284, 363, 421, 508). Copies: values only. Locks/syscalls: none. At 10x scale: nothing grows; state is fixed size.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Return `ArrayVec`/`Vec` built only when probing starts; `&[]` for the common empty case | Removes one list allocation per process tick per endpoint | low | Empty-list returns dominate steady state (ProbeController.kt:499-508); per-tick garbage is pure waste (docs/10#2 S1) |
| Fold `createProbeClusterConfig` fields into a const-default `ProbeClusterConfig::new` | Smaller code; no behavior change | low | Defaults repeat across sites (ProbeController.kt:474-490; NetworkTypes.kt:244 defaults `minProbeDelta` to 2 ms) |

## Tests and fixtures

Port `ProbeControllerTest.kt`. It is pure logic with injected timestamps, so no wire fixture is required for acceptance (`fixtures_needed` empty). The tests must pin facts 2-10 exactly; probe cadence changes are client-visible through ramp-up speed (docs/02-media-plane.md#5).

## Open questions

- Where returned `ProbeClusterConfig` lists reach `BitrateProber` in the Jitsi wiring (through `GoogCcTransportCcEngine.processUpdate` or the controller caller) — unverified; resolve when the `GoogCcNetworkController` and `BitrateProber` records exist.
- Whether `enableRepeatedInitialProbing` is ever turned on in the Jitsi stack (only default false observed, ProbeController.kt:153). Resolve by grepping callers of `enableRepeatedInitialProbing` when GoogCcNetworkController.kt:109-113 record is written.
