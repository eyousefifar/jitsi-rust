---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/UnsupportedRtcpPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/UnsupportedRtcpPacket.kt
lang: kt
loc: 29
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP SR, RTCP RR, RTCP SDES, RTCP BYE, RTCP XR]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpPacketTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
---

## Purpose

Placeholder class for an RTCP packet whose type is in the valid RFC 3550 range (192..223) but that this codebase does not implement. It exists so the compound parser can skip such packets safely instead of rejecting the whole datagram (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/UnsupportedRtcpPacket.kt:19-27).

## In the system

`RtcpPacket.parse` chooses it in the fallback branch when the type is inside `RTCP_PACKET_TYPE_RANGE` (192..223) but matches no known class (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt:96-101; range at jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt:48). `RtcpTermination`'s else branch logs it as unhandled (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:89-99). Types outside the range throw `InvalidRtcpException` instead (RtcpPacket.kt:97-100).

## Behavior notes

1. The class adds no fields; header field access comes from the `RtcpPacket` base (UnsupportedRtcpPacket.kt:23-27).
2. Its length is the length-field-derived size, so compound iteration skips the full body (RtcpPacket.kt:79-82).
3. `clone` copies the buffer (UnsupportedRtcpPacket.kt:28).
4. Forward compatibility: a new RTCP type from a future RFC parses as this class rather than failing the compound; this matches the docs requirement that unknown elements not break parsing (docs/04-protocol-reference.md:174, R-pr-003, stated for stanzas and applied here to RTCP bytes).

## Rust design

`RtcpPacket::Unsupported { packet_type: u8 }` enum variant over the borrowed slice; no dedicated struct. Keep the exact type-range rule (fact 2 context): 192..223 skip, otherwise parse error. This is a faithful one-to-one mapping; nothing else changes.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): one object per unsupported sub-packet upstream; the Rust variant is a tag plus slice, so effectively zero. Copies: none. No locks, no syscalls. At 10x scale: unsupported types are rare; nothing breaks.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Tag-only enum variant instead of a heap object | Removes the allocation per unsupported sub-packet | low | No data beyond the type tag exists (docs/10#2 S4) |

## Tests and fixtures

Port the `RtcpPacketTest.kt` case that parses type 195 and asserts `UnsupportedRtcpPacket` (jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpPacketTest.kt:30-40). Inline bytes; no fixture file needed (`fixtures_needed` empty). The compound-level unsupported path is additionally covered by `CompoundRtcpParserTest.kt:61-97` in the transform layer.

## Open questions

- none
