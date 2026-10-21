---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt
lang: kt
loc: 108
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTCP SR, RTCP RR, RTCP SDES, RTCP BYE, RTCP XR]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSdesPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpXrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/UnsupportedRtcpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
---

## Purpose

Abstract base of every RTCP sub-packet and the single-packet parse dispatcher. It binds a type and length to a buffer window, exposes the header fields, and maps each packet type to its concrete class: SR 200, RR 201, SDES 202, BYE 203, XR 207, the RTCP feedback family, and `UnsupportedRtcpPacket` for valid-range unknowns (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt:76-104).

## In the system

`CompoundRtcpPacket.parse` calls `RtcpPacket.parse` once per sub-packet (CompoundRtcpPacket.kt:38). `SingleRtcpParser` in the transform layer calls it for one non-compound packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt:37-45). `RtcpTermination` pattern-matches the returned subtypes to decide forward, ignore, or log (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:58-99). All packet subclasses extend this class and implement `clone`.

## Behavior notes

1. `parse` computes the byte length as `(lengthField + 1) * 4` and rejects the packet when it exceeds `bytesRemaining` (RtcpPacket.kt:79-82). The constructed packet's `length` is this computed size, not the caller's window.
2. Dispatch is on type only; there is no version check. A zero version with an unknown type fails as `InvalidRtcpException "type $packetType"` (RtcpPacket.kt:96-101, 107-108).
3. Valid but unimplemented types are 192..223 (`RTCP_PACKET_TYPE_RANGE`, jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt:48) and parse as `UnsupportedRtcpPacket` instead of failing (RtcpPacket.kt:96-100).
4. `packetLength` is computed once at construction from the length field (RtcpPacket.kt:67). Compound iteration advances by it.
5. `payloadVerification` is overridden to the constant `"rtcp"`, deliberately disabling the payload hash used for duplicate-drop debugging, because RTCP packets are mutated often (RtcpPacket.kt:69-72).
6. `senderSsrc` and `version` are writable through the base class; they edit the buffer in place (RtcpPacket.kt:47-49, 63-65).
7. `InvalidRtcpException` embeds the first 8 header bytes as hex (RtcpPacket.kt:107-108).

## Rust design

`enum RtcpPacket<'a> { Sr(RtcpSrPacket<'a>), Rr(..), Sdes(..), Bye(..), Xr(..), Fb(RtcpFbPacket<'a>), Unsupported { packet_type: u8 }, }` produced by `fn parse(buf: &'a [u8]) -> Result<RtcpPacket, InvalidRtcp>`. Keep the exact facts 1-3 semantics: words-minus-one sizing, type-only dispatch, 192..223 as unsupported. The enum replaces the class hierarchy and makes `RtcpTermination`'s match exhaustive. `clone` disappears: sub-packets borrow the datagram, and an owned variant copies via `Bytes::copy_from_slice` only at an SRTCP or forwarding boundary. In-place SSRC writes (fact 6) need `&mut [u8]` accessors on the SR variant.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): parse allocates one subtype object per sub-packet and no data copies; dispatch is a when-chain of integer comparisons. No locks, no syscalls. At 10x scale, cost scales with sub-packets per datagram and stays far below RTP-path cost.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrowing enum instead of heap subtype per sub-packet | Removes one allocation per RTCP sub-packet and the clone cost | low | Same data, same buffer; the object exists only to carry a type tag and offsets (docs/10#2 S4) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpPacketTest.kt` (68 lines): unsupported-but-valid type 195 yields `UnsupportedRtcpPacket` (lines 30-40), all-zero data throws `InvalidRtcpException` (41-57), a length field beyond the buffer throws (58-68). Wire fixtures `fixtures/rtcp/` (shared with the compound record) cover the same cases on the compound path.

## Open questions

- `SingleRtcpParser` is dead in the main tree (RtcpParsers record, its "In the system"). If the port drops it, `RtcpPacket::parse` keeps only the compound caller; confirm at port time.
