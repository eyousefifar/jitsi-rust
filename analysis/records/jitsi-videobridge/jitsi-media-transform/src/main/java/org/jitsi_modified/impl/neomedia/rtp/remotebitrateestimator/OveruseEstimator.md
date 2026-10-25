---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseEstimator.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseEstimator.java
lang: java
loc: 330
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [abs-send-time]
rust_crates: [tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/InterArrival.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OverUseDetectorOptions.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java]]"
---
## Purpose

Kalman filter over the inter-arrival deltas. It estimates the slope (bytes to delay) and offset (queued delay, ms) of the one-way-delay gradient, plus the noise variance. The offset feeds the over-use detector. Lineage: `webrtc/modules/remote_bitrate_estimator/overuse_estimator.cc` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseEstimator.java:25-31).

## In the system

One instance lives inside `RemoteBitrateEstimatorAbsSendTime.Detector` (RemoteBitrateEstimatorAbsSendTime.java:409-435). The caller updates it once per `InterArrival` delta tuple with `tDelta = deltas[1]`, `tsDeltaMs = deltas[0] * kTimestampToMs` (abs-send-time based), `sizeDelta = deltas[2]`, the detector's previous hypothesis, and `nowMs` as system time (RemoteBitrateEstimatorAbsSendTime.java:263-272). Its `getOffset`, `getNumOfDeltas`, and `getVarNoise` feed the detector and the rate-control input (RemoteBitrateEstimatorAbsSendTime.java:274-276, 304-308). This is the delay-gradient core of R-mx-003 (docs/02-media-plane.md#5 item 3).

## Behavior notes

Constants: delta counter cap 1000, min-frame-period history length 60 (OveruseEstimator.java:45-47).

1. State: `slope`, `offset`, `prevOffset`, `avgNoise`, `varNoise`, `numOfDeltas`, the 2x2 covariance `E`, the process-noise pair, and a circular `tsDelta` history of 60 slots initialized to `Double.MAX_VALUE` (OveruseEstimator.java:68-120, 122-142). Initial values come from `OverUseDetectorOptions` (OveruseEstimator.java:130-136).
2. Scratch vectors `h`, `Eh`, `K`, `IKh` are preallocated fields. The class comment states this exists to avoid per-update allocation (OveruseEstimator.java:74-96). The `tsDelta` history is a circular buffer specifically to avoid `List<Double>` autoboxing (OveruseEstimator.java:108-118, 281-301).
3. `update` computes the min frame period over the last 60 `tsDelta` values by linear scan, then `tTsDelta = tDelta - tsDelta` (OveruseEstimator.java:192-193, 281-301).
4. `numOfDeltas` increments and saturates at 1000 (OveruseEstimator.java:195-197).
5. Covariance prediction adds the process noise to the diagonal. While the hypothesis is over-using with a shrinking offset, or under-using with a growing offset, `E[1][1]` gains an extra `10 * processNoise[1]` (OveruseEstimator.java:199-209).
6. The observation vector is `h = [sizeDelta, 1]`; the residual is `tTsDelta - slope * sizeDelta - offset` (OveruseEstimator.java:211-219).
7. The residual is clamped to plus or minus `3 * sqrt(varNoise)` before the noise estimate updates. The comment says very late frames, such as periodic key frames, do not fit the Gaussian model (OveruseEstimator.java:222-228).
8. The noise estimate updates only in the stable (normal) state: `alpha = 0.01`, dropping to `0.002` after 300 deltas; `beta = (1 - alpha) ^ (tsDelta * 30 / 1000)`; both `avgNoise` and `varNoise` are exponential averages; `varNoise` floors at 1 (OveruseEstimator.java:220, 230-233, 303-329).
9. Kalman gain: `K = Eh / (varNoise + h.Eh)`, then the covariance update `E = E * (I - K h)`. A positive-semi-definite check follows; failure throws `IllegalStateException` (OveruseEstimator.java:235-262).
10. State correction: `slope += K[0] * residual`; `offset += K[1] * residual`; `prevOffset` keeps the pre-update offset (OveruseEstimator.java:264-266).
11. Call order matters: the hypothesis passed to `update` is the detector state from before this round's `detect` (RemoteBitrateEstimatorAbsSendTime.java:268-276). The port must keep this one-step-lag ordering.
12. All math is `double`; no `float` fields exist here (OveruseEstimator.java:68-120).

## Rust design

`struct OveruseEstimator` with fixed-size arrays; no heap after construction.

- `e: [[f64; 2]; 2]`, `process_noise: [f64; 2]`, `ts_delta_hist: [f64; 60]` with an insert index, and scalar fields for slope, offset, prev_offset, avg_noise, var_noise, num_of_deltas. The `f64::MAX` seeding of the history is kept (OveruseEstimator.java:141, 281-291).
- The scratch vectors become locals `let mut h = [0.0; 2]` etc.; on the Rust stack they cost nothing, which satisfies the intent of fact 2 without member fields.
- `fn update(&mut self, t_delta: i64, ts_delta: f64, size_delta: i32, current_hypothesis: BandwidthUsage, system_time_ms: i64)` ports facts 3-10 in the same order. `f64` everywhere (fact 12).
- The positive-semi-definite check (fact 9) becomes a `debug_assert!` plus a typed error path. A faithful port should never trip it; a silent wrong answer is worse than a panic.
- The `delay_variation_estimation` time-series point becomes a `tracing` trace event with the same fields (OveruseEstimator.java:268-278).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per update: zero by design; facts 2 and the preallocated history. Keep it zero in Rust.
2. Copies: none; scalars and fixed arrays.
3. Locks: none inside; the caller's monitor covers it (RemoteBitrateEstimatorAbsSendTime.java:200).
4. Syscalls: none.
5. At 10x scale: one update per completed timestamp group. The only super-linear step is the 60-slot min scan (fact 3), about 60 compares of `f64`; negligible. Nothing breaks first.
6. Techniques: S1 discipline (docs/10-performance-playbook.md#2); preserve the allocation-free design.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep scratch math on the stack as fixed arrays instead of member scratch fields | Removes per-instance scratch state; zero marginal cost | low | 2x2 f64 arrays fit in registers; member scratch only existed to dodge Java GC (docs/10#5 item 1) |

## Tests and fixtures

No upstream test covers this class (verified by grep of the test tree — no reference in jitsi-media-transform/src/test); `tests_to_port` is empty for that reason. The port must add golden tests: a constant-rate trace where offset converges near zero; a injected queue-growth trace where offset rises; the clamp of fact 7; the hypothesis-gated noise update of fact 8; and the call-order lag of fact 11. Pure logic; no wire fixture.

## Open questions

1. Golden numbers for the tests above are not present in this repo. Deriving them from first principles risks drift from the Java float order. blocked: needs either a one-off Java run of the class on crafted traces (JDK + maven build not provisioned in this environment) or libwebrtc's `overuse_estimator_unittest.cc`, which is not under `reference/` (reference/webrtc is webrtc-rs).
