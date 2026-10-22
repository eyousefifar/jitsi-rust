---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt
lang: kt
loc: 89
kind: test
priority: 2
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/DelayStats.kt]]"
---

## Purpose

Acceptance test for `DelayStats`, the delay histogram. It pins bucket assignment, the JSON bucket export, p99/p999 bounds, and constructor validation.

## In the system

Tests `DelayStats` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/DelayStats.kt]]). Kotest `ShouldSpec` with `InstancePerLeaf`, so each leaf gets a fresh `DelayStats`.

## Behavior notes

1. Average and max work over `addDelay` samples: 100x1 plus 100x5 gives average 3.0; adding 100 after gives max 100 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt:33-44).
2. Bucket JSON keys are literal `"0_to_2_ms"`, `"2_to_5_ms"`, `"5_to_200_ms"`, `"200_to_999_ms"`, `"999_to_max_ms"` for edges `[0,2,5,200,999,MAX]` — this is the exact `BucketStats` key format the source record marks unverified (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt:46-60).
3. p99/p999 bounds come from bucket edges: empty buckets give -1; 1000 samples of 1 give p99 2; adding two 4s moves p999 to 5 while p99 stays 2 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt:62-80).
4. Thresholds must be ascending; `listOf(2, 10, 5)` throws `IllegalArgumentException` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/DelayStatsTest.kt:83-87).

## Rust design

Port as `crates/bridge::stats::delay_stats::tests`. The Rust port must reproduce the bucket-key format `<low>_to_<high>_ms` (or `<high>_to_max_ms`) and the p99/p999-over-buckets rule. Keep the `[0, 2, 5, 200, 999, u64::MAX]` edge vector as a test literal.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::stats::delay_stats::tests`. Vectors worth keeping: edges `[0,2,5,200,999,MAX]`, the 100x1/100x5 average case, and the 200/800/2000-sample p99/p999 ramp. No fixtures.

## Open questions

none
