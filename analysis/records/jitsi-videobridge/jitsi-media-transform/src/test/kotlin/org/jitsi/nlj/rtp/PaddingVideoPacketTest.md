---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt
lang: kt
loc: 57
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt]]"
---

## Purpose

Acceptance test for `PaddingVideoPacket.create`. Builds a padding packet of a given total length from a pooled buffer holding stale bytes, and checks the synthesized header.

## In the system

Acceptance check for the `PaddingVideoPacket` record. It stubs `BufferPool.getBuffer` to return a buffer pre-filled with garbage, proving `create` overwrites the header.

## Behavior notes

1. The pool returns 1500 bytes whose first 16 bytes hold bogus values (`0xF7 0xF8` version/reserved garbage, nonzero CSRC count and extension length); `create(267)` must still produce a parseable packet (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt:29-38).
2. The synthesized header is a minimal 12-byte fixed RTP header: `headerLength == 12` and `payloadLength == 267 - headerLength` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt:39-44).
3. The padding bit is set, `paddingSize == payloadLength` (the whole payload is padding), and `version == RtpHeader.VERSION` (2) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt:45-53).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::padding::tests` behind the `PaddingVideoPacket` port. In Rust the test gets a dirty `BytesMut` from the pool, calls `create_padding_packet(pool, 267)`, and asserts the three header facts. The dirty-buffer precondition is the point: zeroing plus fixed-header writes must mask stale bytes.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `PaddingVideoPacket` record's `tests_to_port`. Vector extracts worth porting: the 16-byte garbage prefix (`F7 F8 04 54 47 35 08 10 25 A2 71 9C 23 9F CA 3D`) and total length 267. No binary fixtures.

## Open questions

none
