---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt
lang: kt
loc: 158
kind: test
priority: 2
target: bridge
subsystem: media.observability
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-010]
touchpoints: [RTCP]
rust_crates: [tokio, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
---

## Purpose

Acceptance test for `EndpointConnectionStats` RTT computation from SR/RR pairs. It pins the round-trip arithmetic and every degenerate case.

## In the system

Tests `EndpointConnectionStats` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]). Uses `FakeClock` and a listener that records published RTT. SR/RR packets are MockK mocks, so only `senderInfo.compactedNtpTimestamp` and report-block fields matter to the port.

## Behavior notes

1. SR timestamp 100, RR received 60 ms later with `delaySinceLastSr` 50 ms gives RTT 10.0 (plusOrMinus 0.1): the 60-50 remainder (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt:51-66).
2. An RR whose `lastSrTimestamp` is 0 but `delaySinceLastSr` is 50 ms still produces RTT 10.0 — the match is by sender SSRC, not by timestamp equality (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt:113-130).
3. `delaySinceLastSr` of 0 with no resolvable SR means "no update": the listener never fires (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt:85-99).
4. An RR report block whose SSRC has no matching SR produces no update (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt:102-112). The delay fraction helper converts ns via `* .000065536` (1/65536 s) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt:134).

## Rust design

Port as `crates/bridge::stats::endpoint_connection_stats::tests` with a deterministic `Clock` trait instead of `FakeClock`. Replace MockK with small SR/RR structs holding the four fields the estimator reads. Pin the tolerance `plusOrMinus(0.1)` and the no-update cases.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::stats::endpoint_connection_stats::tests`. Vectors: `(srTs=100, elapse=60ms, delay=50ms) -> rtt=10.0`; `(0, 60ms, 0) -> no update`; `(0, 60ms, 50ms) -> 10.0`; unmatched SSRC -> no update. No wire fixtures.

## Open questions

none
