---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingSsrcStatsTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingSsrcStatsTest.kt
lang: kt
loc: 166
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-010]
touchpoints: [RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt]]"
---

## Purpose

Acceptance test for `IncomingSsrcStats`: extended-highest-sequence math, loss counts, and the change-gated snapshot.

## In the system

`IncomingSsrcStats` is declared inside `IncomingStatisticsTracker.kt` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]). Shares its jitter reference table with `JitterStatsTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt]]).

## Behavior notes

1. `calculateExpectedPacketCount(base, max, cycles, initial)` vectors: `(0,1,0,10) -> 10`, `(0,65530,1,10) -> 17`, `(0,65530,2,10) -> 17 + 65536` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingSsrcStatsTest.kt:77-103).
2. A lossy series of 11 packets spanning 0..16 yields `numExpectedPackets` 17 and `cumulativePacketsLost` 6 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingSsrcStatsTest.kt:104-141).
3. `getSnapshotIfActive` returns null on a second call with no new packet, and non-null again after one more packet: snapshots are change-gated (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingSsrcStatsTest.kt:142-163).
4. The jitter table (seq 1..13) is the toncar.cz RFC 3550 series, same values as the `JitterStats` test (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingSsrcStatsTest.kt:55-71).

## Rust design

Port as `crates/bridge::pipeline::incoming_statistics_tracker::tests`. Expose `calculate_expected_packet_count` as a pure function for the vector test; assert snapshot gating with an `Option` return.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::incoming_statistics_tracker::tests`. Vectors: the three expected-count tuples and the 0,1,3,5,6,7,8,9,11,13,16 loss series. No fixtures.

## Open questions

none
