---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt
lang: kt
loc: 115
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTCP SR, RTCP RR, RTCP SDES, RTCP BYE, RTCP XR, RTCP report block]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt]]"
---

## Purpose

Byte-level accessor layer for the fixed 8-byte RTCP header block of RFC 3550 section 6.1 (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt:29-49): version (2 bits), padding flag (1 bit), report/source count (5 bits), packet type (1 byte), length (2 bytes, 32-bit words minus one), and sender SSRC (4 bytes). All functions are static reads and writes into a caller buffer at a caller offset. No instances exist; `RtcpHeaderBuilder` is the write-side value object.

## In the system

`RtcpPacket` exposes every header field by delegating to these functions at the packet's offset (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt:47-65). `RtcpPacket.parse` reads type and length through it to dispatch and to size each sub-packet (RtcpPacket.kt:78-79). Every RTCP builder in the rtp crate embeds an `RtcpHeaderBuilder` and finalizes type, count, and length in its `writeTo` (for example jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt:222-227). `SIZE_BYTES = 8` spans the first word plus the sender SSRC; compound parsing uses it as the minimum advance unit (RtcpHeader.kt:52-58; CompoundRtcpPacket.kt:36).

## Behavior notes

1. Field layout: version is bits 0-1 of byte 0, padding is bit 2, count is bits 3-7, type is byte 1, length is bytes 2-3, SSRC is bytes 4-7 (RtcpHeader.kt:53-88).
2. The length field semantics are words-minus-one including header and padding; the doc comment quotes RFC 3550's rationale for the offset of one (RtcpHeader.kt:39-44). Convert with `(lengthField + 1) * 4` at call sites (RtcpPacket.kt:67, 79; RtpUtils.kt:27-32).
3. Getters have no bounds or sanity checks: a short buffer throws an array-index exception, and no function validates version 2 or the count range (RtcpHeader.kt:59-88). Validation happens only in `RtcpPacket.parse` type and length checks.
4. `RtcpHeaderBuilder` defaults: version 2, no padding, reportCount -1, packetType -1, length -1, senderSsrc 0 (RtcpHeader.kt:92-99). `build()` allocates a fresh 8-byte array; `writeTo` writes into an existing buffer (101-114).
5. Builders set `reportCount` and `length` as a side effect inside `writeTo` via `apply` on the shared builder object (RtcpHeader.kt usage pattern, e.g. RtcpSrPacket.kt:223-227). A builder reused across writes is therefore mutated per write.

## Rust design

`#[derive(Copy, Clone)] struct RtcpHeader { version: u2 via u8, padding: bool, count: u8, packet_type: u8, length: u16, sender_ssrc: u32 }` plus `fn parse(buf: &[u8]) -> Result<RtcpHeader, ParseError>` and `fn write(&self, buf: &mut [u8])`. Bounds and version checks move into `parse`, which is a safe improvement: upstream reads unchecked arrays (fact 3). Keep `RtcpHeaderBuilder` as a plain struct with `Default`, but make the port's builders compute length and count from the payload instead of relying on the caller to mutate the builder (fact 5), so reuse bugs cannot happen. Byte order is big-endian throughout; use `bytes::Buf`/`BufMut` or plain slice indexing.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): zero allocations for the static accessors; one 8-byte allocation per `RtcpHeaderBuilder.build()` (RtcpHeader.kt:102), which happens per built RTCP packet, not per forwarded packet. Copies: none beyond the field writes. No locks, no syscalls. At 10x scale this is per-RTCP-datagram arithmetic; nothing breaks.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Copy` header struct parsed once per sub-packet instead of repeated raw byte reads | One pass over the header, typed values reused by all consumers | low | Every field access upstream re-reads the buffer through static calls (RtcpPacket.kt:47-65); a single parse is strictly cheaper and branch-predictable |

## Tests and fixtures

No dedicated upstream test exists for RtcpHeader. Coverage comes indirectly through every packet builder test (RtcpSrPacketTest, RtcpRrPacketTest, RtcpPacketTest, CompoundRtcpPacketTest), which all assert header bytes. Acceptance for the port: the wire fixtures in `fixtures/rtcp/` must decode to the expected header fields. The `Tests and fixtures` reason for an empty `tests_to_port` is this indirect coverage.

## Open questions

- The class doc carries a TODO to unify bit utilities with RtpHeader (RtcpHeader.kt:48). In the Rust port one shared bitfield helper should serve both; decide its home when the RTP header record is written.
