---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt
lang: kt
loc: 69
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: replace
risk: medium
requirements: [R-ar-003, R-mx-006, R-mx-002]
touchpoints: [RTP, SRTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/PacketInfoQueueTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/ByteArrayBufferImpl.java]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/UnparsedPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/PayloadVerificationPlugin.kt]]"
---

## Purpose

Base class of the whole packet hierarchy. A `Packet` is a (buffer, offset, length) view with three powers: zero-copy retype to a sibling type (`toOtherType`), deep clone into a fresh pooled buffer with headroom (`clone`/`cloneBuffer`), and a payload fingerprint for debug verification (`payloadVerification`). Every RTP, RTCP, and unparsed packet in the media path inherits from it.

## In the system

Three direct subclasses exist: `UnparsedPacket` (UnparsedPacket.kt:21), `RtpPacket` (RtpPacket.kt, class header at `: Packet(buffer, offset, length)`), and `RtcpPacket` (RtcpPacket.kt:41-46). The retype chain is the parse pipeline: `RtpParser` retypes generic packets to `AudioRtpPacket`/`RedAudioRtpPacket`/`VideoRtpPacket` over the same buffer (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:49-58), `VideoParser` retypes again to codec packets (VideoParser.kt:164), the RED handler retypes back to `AudioRtpPacket` (AudioRedHandler.kt:283), and the SRTP layer retypes decrypted RTCP to `UnparsedPacket` (SrtpTransformer.kt:217, 276). Deep clones feed retransmission: `PacketInfo.clone` clones the packet (PacketInfo.kt:204) and `PacketCache` clones on insert (PacketCache.kt:195). Buffers come from the rtp `BufferPool`, wired to the global `ByteBufferPool` by the `jvb` binary (Main.kt:261-262). The debug `PayloadVerificationPlugin` consumes `payloadVerification` per packet.

## Behavior notes

1. `Packet` extends `ByteArrayBufferImpl` and is `Cloneable`; `clone()` is abstract, so every subclass must implement deep copy (Packet.kt:22-31).
2. `toOtherType` is inline and allocates nothing: it calls the target constructor with the same `buffer`, `offset`, `length` (Packet.kt:27-29). Retype is a wrapper swap over identical bytes.
3. `payloadVerification` defaults to `"len=$length hashCode=<hash of segment>"`, where the hash is the 31-multiplier Java-style hash of the byte segment (Packet.kt:40-41; ByteArrayExtensions.kt:142-148). `RtcpPacket` overrides it to the constant `"rtcp"` because RTCP is rewritten so often (RtcpPacket.kt:72). `Vp8Packet`/`Vp9Packet` define their own notions of payload.
4. `cloneBuffer(bytesToLeaveAtStart)` allocates `bytesToLeaveAtStart + length + BYTES_TO_LEAVE_AT_END_OF_PACKET` from `BufferPool.getArray` and copies the segment at the given start offset (Packet.kt:51-60).
5. `BYTES_TO_LEAVE_AT_END_OF_PACKET = 20` exists so adding an SRTCP auth tag needs no reallocation (Packet.kt:62-68).
6. Subclasses pick the start headroom: `RtpPacket.clone` leaves 10 bytes (RtpPacket.kt:405-409, constant at 620) and copies `pendingHeaderExtensions` in `postClone` (RtpPacket.kt:411-414). `UnparsedPacket` deliberately uses the same 10 bytes so its buffer can become an `RtpPacket` without moving data (UnparsedPacket.kt:29-37).
7. Clone is on the hot path: retransmission caches (`PacketCache.kt:195`) and per-branch `PacketInfo` copies (`PacketInfo.kt:204`) each allocate one pooled array per cloned packet.

## Rust design

Replace the class hierarchy with one owned buffer plus a type tag; do not mirror inheritance.

- `struct Packet { buf: BytesMut, offset: usize, len: usize, kind: PacketKind }` where `PacketKind` is an enum (`Unparsed`, `Rtp`, `Rtcp`, `AudioRtp`, `VideoRtp`, `Rtx`, ...). Retyping (fact 2) becomes `packet.kind = ...`: free, no copy, no constructor call. This removes the reason `toOtherType` exists.
- Clone becomes `fn clone_in_pool(&self, pool) -> Packet`: one pooled `BytesMut` sized `headroom + len + 20`, copy, set `offset = headroom` (facts 4-6). Constants 10 (RTP-family start headroom) and 20 (end) port as named constants; wire behavior depends on them (the 20-byte tail is where the SRTP auth tag is written).
- Parsing is separate from storage: parse functions borrow `&[u8]` slices and return typed views. This matches the upstream parse-once rule (R-mx-002) and removes the Kotlin pattern of cached fields on the wrapper (`_sequenceNumber` and friends in RtpPacket.kt).
- `payloadVerification` ports as a debug-only helper on the packet: format `"len=$len hashCode=..."` using the same 31-multiplier hash over the segment (Packet.kt:41; ByteArrayExtensions.kt:142-148), so debug logs stay comparable with upstream. RTCP keeps the constant `"rtcp"` override.
- Pool discipline: the handle's `Drop` returns the buffer, per [jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.md] and R-ar-003. Upstream's manual `postClone` bookkeeping (fact 6) becomes plain struct copy of small metadata.
- Safe change from upstream: packet type as an enum tag instead of a class tower. Observable behavior (bytes on the wire, headroom sizes, clone semantics) is unchanged.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero for retype (fact 2); one pooled array per clone (fact 7). The Rust design keeps retype at zero and clone as a single pool acquire.
2. Copies: retype copies nothing; clone copies exactly `length` bytes into headroom space (fact 4). No copy can be removed without breaking the retransmission isolation clone provides.
3. Locks: none in the class. Packet ownership follows the endpoint task (R-mx-006).
4. Syscalls: none.
5. At 10x scale: the clone rate (retransmission cache plus forwarding branches) is the memory-bandwidth cost; headroom-pooled clones touch each byte once. Nothing breaks before the pool does.
6. Technique: S1 (pool + headroom) and S4 (in-place field rewrite inside the pooled buffer) from docs/10 section 2. Others do not apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Enum-tag retype instead of wrapper swap | Removes per-retype object allocation and virtual dispatch | low | Checklist item 1: upstream allocates a new wrapper per parse stage (RtpParser.kt:49-58); a tag flip is free (docs/10#2 S4) |
| Headroom-reserved clone with `BytesMut` | One allocation and one `memcpy` per clone, amortized zero after pool warm-up | medium | Checklist items 1-2: clones are per-packet on the retransmit path; pool discipline is R-ar-003 (docs/10#2 S1) |

## Tests and fixtures

Port the buffer-lifecycle checks of `PacketInfoQueueTest.kt` (it observes acquire/return through injected pool functions) and the packet-clone expectations inside the `PacketInfo`/`PacketCache` tests. Required fixture (`rtp/`): one captured RTP and one compound RTCP datagram to drive parse-then-retype chains end to end. Acceptance for clone: a cloned packet's bytes equal the source segment, offset equals the headroom, and capacity leaves 20 bytes at the end.

## Open questions

- The exact SRTP auth-tag write that consumes the 20-byte tail is in the SRTP transform, not this file; confirm the tag length bound (10 or 16 bytes for the profiles in use) when porting `SrtpTransformer` so 20 stays sufficient. Resolve against `SrtpUtil.kt` in a second pass. Currently `unverified`.
