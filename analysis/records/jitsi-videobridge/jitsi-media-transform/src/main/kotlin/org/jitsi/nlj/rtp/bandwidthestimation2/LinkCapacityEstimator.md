---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LinkCapacityEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LinkCapacityEstimator.kt
lang: kt
loc: 75
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControlTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java]]"
---
## Purpose

Tracks an exponential moving average of the link capacity estimate and its normalized deviation. It answers "how far can the AIMD controller trust the current capacity estimate" with an upper and lower bound. It is the WebRTC `link_capacity_estimator` shape (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LinkCapacityEstimator.kt:23-26).

## In the system

`AimdRateControl` owns the only instance as `linkCapacity` and consults it on the decrease paths: throughput above the upper bound resets it, decreases clamp to `estimate * beta`, throughput below the lower bound resets again, and overuse feeds `onOveruseDetected(estimatedThroughput)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt:61, 220-221, 277-278, 293-300). The stable target rate surfaces to `GoogCcNetworkController` via `bandwidthEstimation.getEstimatedLinkCapacity()` (GoogCcNetworkController.kt:471, 497). The classic estimator has no counterpart class; its capacity memory lives inside the classic `AimdRateControl` (linked record) — do not confuse the two.

## Behavior notes

1. State: `estimateKbps: Double?` and `deviationKbps`, initialized to 0.4 (LinkCapacityEstimator.kt:28-29).
2. `upperBound()` returns `estimate + 3 * deviationEstimate`, or `Bandwidth.INFINITY` with no estimate; `lowerBound()` returns `max(0, estimate - 3 * deviationEstimate)`, or `Bandwidth.ZERO` (LinkCapacityEstimator.kt:31-37).
3. `reset()` clears the estimate to null but keeps the deviation (LinkCapacityEstimator.kt:39-41).
4. `onOveruseDetected` updates with alpha 0.05; `onProbeRate` with alpha 0.5 (LinkCapacityEstimator.kt:43-45).
5. The sample is computed as `capacitySample.kbps.toLong().toDouble()`. The comment says this double cast copies a WebRTC bug (`kbps()` instead of `kbps<double>()`) and is kept for bit-exactness (LinkCapacityEstimator.kt:52-55).
6. With no estimate, the first sample seeds it; otherwise it is an EMA with the alpha of fact 4 (LinkCapacityEstimator.kt:56-60).
7. The deviation tracks the squared error normalized by `max(estimate, 1.0)` and is clamped to [0.4, 2.5]; comments give 0.4 ≈ 14 kbit/s and 2.5 ≈ 35 kbit/s at 500 kbit/s (LinkCapacityEstimator.kt:61-68).
8. `deviationEstimateKbps()` returns `sqrt(deviation * estimate)`; it dereferences the estimate, so it is only valid when one exists (LinkCapacityEstimator.kt:71-74). Facts 2 guard it.

## Rust design

`struct LinkCapacityEstimator { estimate_kbps: Option<f64>, deviation_kbps: f64 }` with `upper_bound()`, `lower_bound()`, `reset()`, `on_overuse_detected(Bandwidth)`, `on_probe_rate(Bandwidth)`, `has_estimate()`, `estimate()`. No async, no errors.

- Preserve fact 5 exactly: `(bandwidth.kbps() as i64) as f64`, i.e. truncate the kbps value through an integer before the EMA. Dropping the truncation shifts every subsequent estimate and breaks golden tests.
- Make fact 8's precondition a type-level guarantee: `deviation_estimate()` takes `&self` and is called only inside `upper_bound`/`lower_bound` after the `Option` check, or take `estimate: f64` as a parameter.
- `Bandwidth` comes from the `org.jitsi.nlj.util` port named in the NetworkTypes.kt record. Decide the representation of `Bandwidth.INFINITY` there; this class relies on it as the no-estimate upper bound.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: none; two f64 fields (facts 1-8).
2. Copies: none.
3. Locks: none.
4. Syscalls: none.
5. At 10x scale: called on overuse and probe events, not per packet. Nothing breaks first.
6. Technique: none applies; cold path relative to the packet path (docs/10-performance-playbook.md#5 item 6).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Event-driven scalar math; no per-packet cost to remove |

## Tests and fixtures

No dedicated `LinkCapacityEstimatorTest` exists (no test found under jitsi-media-transform/src/test — verified by grep of the test tree). `AimdRateControlTest.kt` exercises it through the decrease paths of `AimdRateControl`; port it, and add golden unit tests for the bounds (fact 2), the seeding (fact 6), the truncation of fact 5, and the deviation clamp (fact 7). Pure logic; no fixture needed.

## Open questions

1. Whether any downstream consumer depends on the exact double bits of the estimate beyond comparisons. The stable-target path compares with `min` (GoogCcNetworkController.kt:497-498). resolved: comparisons only — `upper_limit`/`lower_limit`/`CapUpperLimit`/`CapLowerLimit` compare and clamp (LinkCapacityEstimator.kt), AimdRateControl clamps against the estimate, and GoogCcNetworkController's stable-target path uses `min` (GoogCcNetworkController.kt:497-498); no serialization or bit-exact arithmetic consumes it, so the Rust port may use any f64 representation; see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.md (corpus complete).
