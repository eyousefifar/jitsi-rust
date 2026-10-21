---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt
lang: kt
loc: 289
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP, RED (RFC 2198), "http://jitsi.org/opus-red"]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/RedRtpPacketTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
---

## Purpose

Parses and builds RED (RFC 2198) audio redundancy packets. `RedPacketParser.decapsulate` destructively strips the RED encapsulation from an `RtpPacket`: it optionally materializes each redundant block as a standalone reconstructed packet, then leaves the packet holding only the primary block payload. `RedPacketBuilder.build` does the reverse and produces a RED packet from a primary plus redundancy packets. Block header codec classes are in the same file.

## In the system

`RtpParser` re-types RED audio packets to `RedAudioRtpPacket` when the negotiated encoding is RED (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:46-55). `RedAudioRtpPacket` owns the two instances used in production: `parser = RedPacketParser(::AudioRtpPacket)` and `builder = RedPacketBuilder(::RedAudioRtpPacket)`; its `removeRed` / `removeRedAndGetRedundancyPackets` wrap `decapsulate` and are single-use via a `removed` flag (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt:24-50). The outgoing side is `AudioRedHandler`, which encapsulates with `RedAudioRtpPacket.builder.build` at line 193 (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt:190-193). The generic `createPacket` lambda exists so decapsulated redundancy packets get the caller's concrete class.

## Behavior notes

1. `decapsulate` walks 4-byte redundancy block headers until it hits the 1-byte primary header, and throws `IllegalArgumentException` if no primary header appears inside the packet (RedPacketParser.kt:40-52).
2. Redundancy blocks are bounds-checked: if any block payload would extend past the packet, it throws (RedPacketParser.kt:56-59).
3. With `parseRedundancy=true`, each redundant block becomes a new packet in a pooled buffer with the 10-byte front and 20-byte tail reserves: fixed 12-byte header copied, CSRC count and X bit cleared, block payload copied (RedPacketParser.kt:61-86).
4. Reconstructed packets get the block's payload type, `timestamp -= timestampOffset`, and a synthesized sequence number: the code assumes redundant blocks are the packets immediately preceding the primary, so `seq -= (blocksRemaining)` (RedPacketParser.kt:88-96). RFC 2198 defines no sequence number; this is an upstream convention, documented in the source comment.
5. Primary-block removal is in place: the RTP header is `arraycopy`-shifted left over the RED data, offset/length are adjusted, and the payload type is set to the primary block's PT. No new buffer (RedPacketParser.kt:103-117).
6. Block header bit layout (RFC 2198): redundancy block is PT(7) + F bit + timestampOffset(14) + blockLength(10); primary block is F=0 + PT(7). `BlockHeader.parse` dispatches on the F bit (RedPacketParser.kt:134-163).
7. `RedundancyBlockHeader` rejects timestamp offsets above 14-bit max 0x3fff at construction (RedPacketParser.kt:187-189, 200-205).
8. `RedPacketBuilder.build` copies the primary header, then 1 + 4*redundancy bytes of block headers, then redundancy payloads, then the primary payload; the timestamp diff is `primary.timestamp - redundancy.timestamp` via `getTimestampDiffAsInt`, which wraps mod 2^32 (RedPacketParser.kt:232-288; util/RtpUtils.kt:109-112). The source comment warns it throws `IllegalArgumentException` indirectly when a diff exceeds 14 bits (the `require` in fact 7 fires on header write) — unverified: the throw path is the constructor requirement, not an explicit check in `build`.
9. The builder result keeps the primary's SSRC, sequence number, and marker; only the payload type changes to `redPayloadType` (RedPacketParser.kt:285-287).

## Rust design

- `struct RedBlockHeader { pt: u8, timestamp_offset: u16, length: u16 }` plus an enum `BlockHeader { Primary(u8), Redundancy(RedBlockHeader) }` with `parse(&[u8]) -> Result<...>` and `write(&mut [u8]) -> usize`. Keep the exact bit layout (fact 6) and the 0x3fff require (fact 7).
- `fn decapsulate(packet: &mut RtpPacket, parse_redundancy: bool, pool: &BufferPool) -> Result<Vec<RtpPacket>, RedParseError>`: keep the destructive in-place primary strip (fact 5) and the synthesized sequence numbers (fact 4). The generic `createPacket` lambda disappears: the Rust pipeline stores codec state next to the packet (see the RtpPacket record's Rust design), so all reconstructed packets are plain `RtpPacket`s.
- `fn build(red_pt: u8, primary: &RtpPacket, redundancy: &[RtpPacket], pool: &BufferPool) -> Result<RtpPacket, RedBuildError>`; return a typed error when the timestamp diff exceeds 14 bits instead of relying on the indirect throw (fact 8).
- Ownership: one buffer per packet from the pool; decapsulation of the primary never allocates (fact 5). Errors drop the packet at the pipeline node, matching AudioRedHandler's invalid-RED counter behavior (AudioRedHandler.kt stats lines 89-96).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: one pooled buffer per reconstructed redundancy packet (fact 3); zero for plain decapsulation (fact 5); one pooled buffer per build (fact 8). Counts are already minimal; the port must not regress.
2. Copies: primary decapsulation is one in-buffer header shift, no copy of the payload (fact 5). Redundancy materialization copies each block once into its new buffer (fact 3). Build copies header + payloads once (fact 8). Nothing removable.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: RED runs only on audio with redundancy negotiated (docs/10#4 M2: RED only where loss demands it). Cost is dominated by the per-block copy; nothing breaks first.
6. Techniques: S1 (pool discipline) applies; nothing else.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse the packet's own pooled buffer for reconstructed blocks when the reserves fit, else allocate | Saves allocations on the common 1-redundancy-block case | medium | Audio RED forward path materializes blocks per packet under loss; docs/10#2 S1. Keep the fallback allocation so the wire bytes stay identical |
| Return an iterator over block headers instead of materializing when the caller only forwards the primary | Skips per-block work when `parseRedundancy=false` | low | `AudioRedHandler` often forwards the primary only; the parse loop is pure header arithmetic (fact 1) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/RedRtpPacketTest.kt` (decapsulation with and without redundancy materialization, sequence/timestamp reconstruction, builder round-trip, malformed-packet throws). Fixture `rtp/`: one Opus/RED packet with two redundancy blocks, plus its expected decapsulated primary and two reconstructed packets; one builder input/output pair. Link the consumer records [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]] for their share of the semantics.

## Open questions

- The `RedPacketParser` instance inside the internal `RtpRedPacket` helper creates plain `RtpPacket`s (RedPacketParser.kt:216); it exists only for library tests. Confirm no production user relies on it when porting the tests. Resolve by grepping rtp/ and jitsi-media-transform/ at port time.
