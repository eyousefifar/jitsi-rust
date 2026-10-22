---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTerminationTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTerminationTest.kt
lang: kt
loc: 144
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTCP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
---

## Purpose

Acceptance test for `RtcpTermination`: the bridge strips receiver report blocks from compound RTCP before forwarding, and recycles the original buffer.

## In the system

Tests `RtcpTermination.processPacket` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]). Overrides `BufferPool.get/returnBuffer` to observe pool traffic, and forces lazy `RtcpSrPacket.reportBlocks` access inside the notifier mock to mirror real parsing.

## Behavior notes

1. A compound packet (NACK + SR without report blocks) is forwarded intact: length equals header + sender-info, reportCount 0, no buffer returned (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTerminationTest.kt:78-98).
2. An SR carrying one report block is forwarded with the report blocks removed; length shrinks to header + sender-info and reportCount drops to 0 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTerminationTest.kt:99-129).
3. The original compound buffer goes back to the pool exactly once after rewriting (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTerminationTest.kt:130-133).
4. Compound construction concatenates NACK bytes then SR bytes into one buffer (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTerminationTest.kt:139-144).

## Rust design

Port as `crates/bridge::pipeline::rtcp_termination::tests`. Replace the pool override with an injected `BufferPool` trait or counting allocator; build the compound packet by concatenating NACK + SR encodings. Assert the forwarded SR length constant (`header + sender info`).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::rtcp_termination::tests`. Vector worth keeping: the report-block literal `(fractionLost=42, cumulativeLost=4242, cycles=1, seq=42, jitter=4242, lsr=23456, dlsr=34567)`. No fixtures.

## Open questions

none
