---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt
lang: kt
loc: 361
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
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControlTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LinkCapacityEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java]]"
---
## Purpose

The send-side AIMD rate controller of GoogCC2: it owns the current delay-based bitrate estimate and moves it additively when close to a known link capacity, multiplicatively when capacity is unknown, and down by factor `beta = 0.85` on over-use. Port of WebRTC `aimd_rate_control.{h,cc}` at branch-heads/7204 (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt:45-53).

Disambiguation: this is a different class from the classic receive-side `remotebitrateestimator/AimdRateControl.java`, which serves the REMB-era estimator with its own `RateControlRegion`/exponential logic. Only the GoogCC2 controller (`DelayBasedBwe`) constructs this one. Do not merge the two ports; see the classic record for that variant.

## In the system

Exactly one constructor in the tree: `DelayBasedBwe.rateControl = AimdRateControl(sendSide = true)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt:52). `DelayBasedBwe` drives it from transport-cc feedback (DelayBasedBwe.kt:94, 132-133, 157, 202-203) and owns its lifetime. `GoogCcNetworkController` reads `rateControlState` and `linkCapacity.estimate` only for statistics (GoogCcNetworkController.kt:678-679). It implements the delay-based half of the estimator that R-mx-003 requires, and its output feeds the allocator path covered by R-mx-004.

## Behavior notes

1. State: configured bounds start at 5 kbps min (`kCongestionControllerMinBitrate`) and 30 Mbps max; `currentBitrate` starts at the max; `latestEstimatedThroughput` mirrors it; `linkCapacity` is a public `LinkCapacityEstimator` (AimdRateControl.kt:54-61).
2. WebRTC's `networkEstimate` field is deliberately omitted as never set in current Chromium (AimdRateControl.kt:63-65); `clampBitrate` therefore only floors at the min configured bitrate (AimdRateControl.kt:310-314).
3. `setStartBitrate` seeds current bitrate, throughput estimate, and marks the estimate initialized (AimdRateControl.kt:93-97). `setMinBitrate` also lifts the current bitrate to the new minimum (AimdRateControl.kt:99-102).
4. `getFeedbackInterval` computes an RTCP budget interval (80-byte RTCP at 5% of current bitrate, clamped to 200 ms - 1000 ms) (AimdRateControl.kt:106-115). No caller exists in this tree (grep of main sources).
5. `timeToReduceFurther`: allow a reduction when `now - timeLastBitrateChange >= clamp(rtt, 10 ms, 200 ms)`; otherwise when a valid estimate exists, allow it only if the measured throughput is below half the current estimate (AimdRateControl.kt:117-129). `initialTimeToReduceFurther` reuses that with `latestEstimate()/2 - 1 bps` as the throughput (AimdRateControl.kt:131-132).
6. Lazy initialization in `update`: after the first non-null throughput sample, wait 5 seconds (`kInitializionTime`), then adopt the throughput as the current bitrate; a `check` asserts `kBitrateWindow <= 5 s` (AimdRateControl.kt:136-156).
7. `changeBitrate` falls back to the last stored throughput when the input carries none, and stores every non-null input throughput (AimdRateControl.kt:202-205).
8. Before initialization, only an over-use input can change the rate; all other inputs return early (AimdRateControl.kt:207-212).
9. State machine: `kBwNormal` moves Hold to Increase; `kBwOverusing` forces Decrease; `kBwUnderusing` forces Hold (AimdRateControl.kt:333-349).
10. Increase branch: if throughput exceeds the link-capacity upper bound, reset the capacity estimate; the increase limit is `1.5 * throughput + 10 kbps`; with a capacity estimate the increase is additive, without it multiplicative; the result is clamped to the limit; `timeLastBitrateChange` advances (AimdRateControl.kt:219-262). The ALR cap inside this branch is dead code because `noBitrateIncreaseInAlr` is fixed false (AimdRateControl.kt:85, 229-237).
11. Decrease branch: candidate is `throughput * 0.85`, minus 5 kbps when above 5 kbps; if the candidate exceeds the current bitrate and a capacity estimate exists, fall back to `capacity * 0.85`; the candidate applies only when lower than current; `lastDecrease` records the drop (zero when no new bitrate was applied); a throughput below the capacity lower bound resets the capacity estimate; the branch ends in Hold and marks the estimate initialized (AimdRateControl.kt:264-305).
12. `multiplicativeRateIncrease`: `alpha = 1.08` when `lastTime == NEVER`, else `1.08 ^ min(elapsed, 1 s)`; the increase is `max(bitrate * (alpha - 1), 1000 bps)` (AimdRateControl.kt:316-325).
13. `additiveRateIncrease`: near-max increase rate times elapsed seconds (AimdRateControl.kt:327-331).
14. `getNearMaxIncreaseRateBpsPerSecond`: assumes 30 fps frames of the current bitrate, 1200-byte packets, response time `2 * (rtt + 100 ms)`, floor 4000 bps/s (AimdRateControl.kt:168-183).
15. `getExpectedBandwidthPeriod`: recovery time `lastDecrease / increaseRate`, clamped to 2 s - 50 s, default 3 s before any decrease (AimdRateControl.kt:185-200).
16. `setEstimate` clamps to the configured floor, stamps `timeLastBitrateChange`, and stamps `timeLastBitrateDecrease` on a decrease (AimdRateControl.kt:158-166).
17. Constants: default RTT 200 ms, backoff factor 0.85 (AimdRateControl.kt:357-360). `rtt` and `inAlr` are public mutable fields the owner sets (AimdRateControl.kt:78-79; DelayBasedBwe.kt:94, 211-213).
18. Invariants: the returned bitrate never drops below the configured minimum (fact 2); the controller never raises the rate in the Decrease branch (fact 11).

## Rust design

`struct AimdRateControl { min_configured: Bandwidth, max_configured: Bandwidth, current_bitrate: Bandwidth, latest_estimated_throughput: Bandwidth, link_capacity: LinkCapacityEstimator, state: RateControlState, time_last_bitrate_change: Option<Instant>, time_last_bitrate_decrease: Option<Instant>, time_first_throughput_estimate: Option<Instant>, bitrate_is_initialized: bool, beta: f64, pub in_alr: bool, pub rtt: Duration }`. `Instant` sentinels `NEVER` become `Option<Instant>`; the `sendSide` flag stays a field even though its only ALR use is dead code, so the port stays diffable against upstream. Keep `Bandwidth` arithmetic in the shared `bridge::bwe` newtype (bps-backed) and the kbps math in `f64` exactly in upstream operation order, including `LinkCapacityEstimator`'s documented double-cast quirk (LinkCapacityEstimator.kt:52-55). Drop `getFeedbackInterval` or port it with a note that no caller exists (fact 4). `update` returns the new bitrate by value; no errors — the `check` at AimdRateControl.kt:142 becomes a compile-time `const` assertion. No async, no locks; owned by the DelayBasedBwe instance on the endpoint BWE task.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): this runs once per transport-cc feedback message (roughly every 25-100 ms per endpoint) and once per process tick, not per packet. Allocations per call: zero (pure arithmetic on primitives). Copies: none. Locks: none. Syscalls: none. At 10x scale, arithmetic dominates nothing; the first breakage would be upstream of this class (feedback parsing), not here. No technique from docs/10 sections 2-4 applies; write "none applies" for the table.

None applies: the class is branch-and-multiply arithmetic at message rate; there is nothing to pool, batch, or offload (AimdRateControl.kt:136-349).

## Tests and fixtures

Port `AimdRateControlTest.kt` wholesale: minimum increase rate on low bandwidth (lines 50-54), 5 kbps/s increase at 90 kbps with 200 ms RTT and at 60 kbps with 100 ms RTT (56-67), increase rate and period after overuse (69-76), estimate bounded by 1.5x acked bitrate (78-89), no decrease when acked bitrate halves but the estimate was already lower (91-109), default period until first overuse (111-117), expected 4 s period after a typical drop (119-136), period clamps at 2 s and 50 s (138-161), and the 5-second initialization bound with null throughputs (163-180). These are pure-logic tests; no wire fixture needed. Note the skipped upstream tests at lines 182-190: they depend on field trials and `setNetworkStateEstimate`, both removed here.

## Open questions

1. `getFeedbackInterval` has no caller in this tree. Whether the Rust port should keep it for parity or drop it; dropping is safe because nothing reads it. resolved: drop it — no main-tree or test caller exists (grep of jitsi-media-transform finds only the definition at AimdRateControl.kt:106); the legacy bwe1 twin is the one with periodic-update callers, and this GoogCC2 class is driven by the engine's onProcessInterval.
2. Upstream comment mismatch at AimdRateControl.kt:137-139 ("first half second" vs the 5 s constant) is inherited from WebRTC; the test pins 5 s (AimdRateControlTest.kt:163-180), so the port follows the code, not the comment. No action needed beyond keeping the test. resolved: recorded — keep the code behavior and the pinning test; do not "fix" the comment.
