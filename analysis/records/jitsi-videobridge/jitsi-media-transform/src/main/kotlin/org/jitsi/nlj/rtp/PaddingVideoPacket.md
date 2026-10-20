---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt
lang: kt
loc: 54
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
---

## Purpose

Synthesizes an all-padding video RTP packet out of a pooled buffer: a 12-byte fixed header plus a zero payload flagged as padding. The bitrate prober sends these packets to probe capacity without carrying media (R-mx-003 probing support).

## In the system

The only producer is `ProbingDataSender.sendDummyData`, which sizes each packet to the remaining probe bytes (header plus up to 255 padding bytes), then sets payload type, SSRC, timestamp, and sequence number from its counters and stamps `packetOrigin` Probing or Padding (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt:160-184). The buffer comes from `BufferPool` (S1 discipline, docs/10-performance-playbook.md#2).

## Behavior notes

1. The constructor is private; construction goes through `create(length)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacket.kt:22-26, 38).
2. `create` cannot clear the buffer before the superclass constructor parses it, so it uses a factory instead: take a pooled buffer, zero-fill `length` bytes, then build the packet (PaddingVideoPacket.kt:32-45). Without the zero-fill, stale pool data would make the parent parse a bogus CSRC count or extension length.
3. After zeroing it sets `version = 2`, recomputes `headerLength` (12 bytes: zeroed buffer implies no CSRCs and no extensions), and sets `paddingSize = payloadLength` (PaddingVideoPacket.kt:46-50).
4. Setting `paddingSize > 0` writes the RTP padding bit and the count into the last byte (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:151-166). So the wire form is: fixed header with P=1 and a final byte holding the padding count.
5. `clone()` throws `NotImplementedError` — padding packets are synthesized on demand, never copied (PaddingVideoPacket.kt:28; asserted in PaddingVideoPacketTest.kt:34-49 only indirectly — the clone throw has no upstream test, `unverified` beyond the source).

## Rust design

`fn create_padding_packet(pool: &BufferPool, length: u8_plus_header) -> PacketInfo` in `bridge::pipeline`: one pooled `BytesMut`, zeroed, fixed 12-byte header written with P=1, version 2, padding count in the last byte, `origin = PacketOrigin::Padding|Probing`, `kind = PacketKind::VideoRtp` (padding rides the video path like upstream, where `PaddingVideoPacket` extends `VideoRtpPacket`). No subclass; no clone path at all — the Rust type simply has no clone for synthesized padding, making upstream fact 5 unrepresentable rather than a runtime throw. Keep the invariant that the buffer is zeroed before any parse runs; in Rust order the writes so parsing never sees stale bytes (fact 2's whole reason).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) one pooled buffer plus one wrapper object per padding packet; the memset of `length` bytes is inherent. (2) No data copy beyond the memset. (3) No locks. (4) No syscalls. (5) At 10x, probing bursts emit padding back to back; the memset and pool round-trip are the only per-packet costs. (6) S1 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pre-zeroed padding buffers in the pool (or a small cache of ready padding packets, header fields rewritten per send) | Removes the memset and header rebuild per padding packet during probe bursts | low: must still set PT/SSRC/seq per packet | docs/10#2 S1: the payload bytes are constant zeros; work that recomputes constant data per packet is waste |

## Tests and fixtures

Port `PaddingVideoPacketTest.kt` exactly: it forces the pool to return a buffer with bogus header bytes and asserts `create` still yields headerLength 12, correct payload length, P bit set, padding count set, and version 2 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/PaddingVideoPacketTest.kt:22-49). That test is the guard for fact 2. No fixtures needed.

## Open questions

- none
