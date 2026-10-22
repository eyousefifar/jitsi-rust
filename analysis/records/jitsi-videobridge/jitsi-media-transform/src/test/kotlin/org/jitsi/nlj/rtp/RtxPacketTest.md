---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt
lang: kt
loc: 73
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: [RTP, RTX]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt]]"
---

## Purpose

Acceptance test for the `RtxPacket` OSN (original sequence number) helpers: read, remove, and add the two-byte OSN at the start of an RTX payload.

## In the system

Acceptance check for the `RtxPacket` record. `RtxHandler` uses these helpers on the receive and send paths.

## Behavior notes

1. Fixture bytes: OSN `0xDE 0xAD` = 57005 after a dummy 12-byte header (V=2, PT=111, seq 5807, ts 1710483662, SSRC 839852602) plus 12 payload bytes (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt:30-50).
2. `getOriginalSequenceNumber` reads the big-endian u16 at the payload start: 57005 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt:53-56).
3. `removeOriginalSequenceNumber` shifts the payload left in place; the remaining payload is byte-identical to the original 12 bytes (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt:58-64).
4. `addOriginalSequenceNumber` on a plain RTP packet writes the packet's own sequence number (5807) as the OSN, which `getOriginalSequenceNumber` then reads back (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt:66-70).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::rtx::tests` behind the `RtxPacket` port. Three tests over the pooled packet view: `rtx_original_sequence_number`, `rtx_remove_original_sequence_number` (assert payload equality), and `rtx_add_original_sequence_number` (assert read-back of the packet's own seq). All edits are in-place `BytesMut` operations, matching the source record's design.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `RtxPacket` record's `tests_to_port`. Vector extracts worth porting: header hex `806f16af 65f3e8ce 320f223a`, OSN `dead` (57005), payload `0102030405060708090a0b0c`. No binary fixtures.

## Open questions

none
