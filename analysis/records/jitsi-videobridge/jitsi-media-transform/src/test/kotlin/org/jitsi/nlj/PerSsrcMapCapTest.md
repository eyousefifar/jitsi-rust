---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt
lang: kt
loc: 152
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP, RED, NACK]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
---

## Purpose

Cross-cutting memory-safety test: drives 2000 distinct SSRCs through six per-SSRC structures and asserts each map stays capped at its `MAX_SSRCS`, so a stream of hostile or random SSRCs cannot grow bridge memory without bound.

## In the system

Tests six independent components through their public `processPacket`/`packetReceived`/`rtcpPacketReceived` entries, reading private map sizes by reflection (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt:41-44,139-151). The constant `n = 2000` exceeds every cap (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt:43-44).

## Behavior notes

1. After 2000 packets, `IncomingStatisticsTracker.ssrcStats`, `DuplicateTermination.replayContexts`, `DiscardableDiscarder.rewriters`, and `AudioRedHandler.ssrcRedHandlers` each hold exactly `MAX_SSRCS` entries (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt:46-81).
2. `RetransmissionRequester.streamPacketRequesters` and `RtcpRrGenerator.senderInfos` cap the same way, the latter fed with 2000 built `RtcpSrPacketBuilder` SRs at `Instant.EPOCH` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt:83-110).
3. The synthetic RTP packets are 50-byte frames with sequential SSRCs, fixed sequence 1, PT 100 (audio PT 111 for RED) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt:114-136).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::per_ssrc_cap_tests` as one shared test module over the six ports. Rust needs no reflection: keep each map behind a `#[cfg(test)] pub fn tracked_len(&self)` or expose the map in a test-visible `Debug` view. Each per-SSRC map should be an LRU or bounded `HashMap` with an eviction policy fixed at port time; this test pins the bound.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

No single source record owns this test (`test_of` is null); it is now listed in the `tests_to_port` of all six tested records. Vector extracts: n=2000 SSRC sweep, PT 100/111, seq 1, ts 456, SR rtpTimestamp 12345. No fixtures.

## Open questions

none
