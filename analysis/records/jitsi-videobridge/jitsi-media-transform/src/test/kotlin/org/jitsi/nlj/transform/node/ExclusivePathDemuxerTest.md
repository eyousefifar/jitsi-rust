---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/ExclusivePathDemuxerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/ExclusivePathDemuxerTest.kt
lang: kt
loc: 91
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt]]"
---

## Purpose

Acceptance test for `ExclusivePathDemuxer`, the RTP/RTCP splitter: a packet goes to at most one path even when several predicates match.

## In the system

`ExclusivePathDemuxer` and `ConditionalPacketPath` are declared in `Node.kt`/`PipelineDsl.kt` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]). The test wires RTP and RTCP predicates plus a second overlapping RTP path.

## Behavior notes

1. An RTCP packet matching only the RTCP predicate reaches exactly that handler (0 for RTP, 1 for RTCP) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/ExclusivePathDemuxerTest.kt:69-75).
2. After adding a second RTP-matching path, an RTP packet reaches only the first matching path; the second RTP path and RTCP path both see 0 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/ExclusivePathDemuxerTest.kt:76-89).
3. Paths are added dynamically via `addPacketPath`, with `name`/`predicate`/`path` set individually (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/ExclusivePathDemuxerTest.kt:54-66).

## Rust design

Port as `crates/bridge::pipeline::tests` (demuxer module). Model the demuxer as `Vec<ConditionalPath>` with first-match-wins dispatch, returning which path took the packet; the test asserts receiver counts. Predicate becomes `fn(&Packet) -> bool`.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::tests`. Behavior to pin: exclusivity (fact 2) and registration order priority. No fixtures.

## Open questions

none
