---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt
lang: kt
loc: 94
kind: test
priority: 2
target: bridge
subsystem: media.observability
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt]]"
---

## Purpose

Acceptance test for `JitterStats`, the RFC 3550 inter-arrival jitter estimator. It pins the jitter recursion against a published reference series.

## In the system

Tests `JitterStats.addPacket(sentTime, receivedTime)` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt]]). Packets are minimal 50-byte RTP shells; only the receive time feeds the math.

## Behavior notes

1. The expected-jitter table is a literal 14-entry series, `(seq, sentMs, recvMs, jitter)`, taken from the VoIP tutorial at toncar.cz — a public worked example of RFC 3550 jitter (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt:55-71).
2. Jitter is checked after every packet with tolerance plusOrMinus 0.001; the sequence reaches values like 0.0625, 0.3711, 0.5979, 1.5788, then decays to 1.3477 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt:79-91).
3. Units are milliseconds in, jitter out in ms (double) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/JitterStatsTest.kt:38-43).

## Rust design

Port as `crates/bridge::stats::jitter_stats::tests`. Copy the 14-tuple table verbatim as a `const` fixture array and assert after each `add_packet`. The same table reappears in `IncomingSsrcStatsTest`; port it once and share it if both modules live in one crate.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::stats::jitter_stats::tests`. The vector extract worth keeping is the full table `(0,0,10,0.0) .. (13,260,271,1.3477)`. No wire fixtures.

## Open questions

none
