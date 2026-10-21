---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt
lang: kt
loc: 100
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP RR, RTCP report block]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
---

## Purpose

Parses and builds the RTCP receiver report (PT 201, RFC 3550 section 6.4.2): an 8-byte header block (including the packet sender SSRC) followed by `reportCount` 24-byte report blocks. The bridge both receives RRs (from endpoints) and generates its own RRs (toward endpoints), so this class is on both wire directions (docs/02-media-plane.md:67, RTCP RR and SR generation).

## In the system

`RtcpPacket.parse` constructs it for type 201 (RtcpPacket.kt:86). Inbound, `RtcpTermination` gives it no special handling; `EndpointConnectionStats` consumes its report blocks for loss and RTT (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:76-77; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt:110-111). Outbound, `RtcpRrGenerator` builds the periodic RR through `RtcpRrPacketBuilder` and packs it into a compound with `createWithMtu` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt:100-135). The Octo `Relay` collects report block SSRCs (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:920).

## Behavior notes

1. `PT = 201`; `REPORT_BLOCKS_OFFSET = 8`, that is the first word plus the packet-sender SSRC (RtcpRrPacket.kt:64-67).
2. `reportBlocks` lazily parses `reportCount` blocks of `RtcpReportBlock.SIZE_BYTES` each (RtcpRrPacket.kt:56-60). No check ties `reportCount` to the packet length; a truncated RR yields an index exception on access (unverified beyond reading the offset math).
3. Builder cap: at most 31 report blocks, enforced in `init` (RtcpRrPacket.kt:75-77). RFC 3550 gives 5 bits for RC, so 31 is the wire maximum.
4. Builder size is `8 + n * 24`; the length field is `sizeBytes / 4 - 1` via `RtpUtils.calculateRtcpLengthFieldValue` (RtcpRrPacket.kt:79-82, 90-98; RtpUtils.kt:27-32).
5. `writeTo` sets the builder's packetType and reportCount as a side effect before writing the header (RtcpRrPacket.kt:91-95).
6. `clone` copies the buffer (RtcpRrPacket.kt:62). Inbound RRs are otherwise treated as read-only; nothing in the main tree mutates one (unverified: grep of mains shows no setter use).

## Rust design

`struct RtcpRrPacket<'a> { buf: &'a [u8] }` with `sender_ssrc()`, `report_blocks() -> impl Iterator<Item = RtcpReportBlock>`, and a parallel owned builder `RtcpRrPacketBuilder { sender_ssrc, report_blocks: Vec<RtcpReportBlock> }` that serializes into a caller buffer or a pooled `Vec<u8>` with 20 bytes of tail room for the SRTCP tag. Keep facts 3-4 exactly (31-block cap, words-minus-one length). Iterate blocks lazily from the buffer instead of materializing the list (fact 2), which also makes the truncated-packet case a bounds error the port should turn into a typed parse failure.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): parse allocates one list plus one object per block; build allocates one pooled buffer per RR. Copies: builder serializes fields once. No locks, no syscalls. At 10x scale: one RR per endpoint per reporting interval; cost is trivial next to the RTP path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Lazy block iteration on parse; values-only builder on build | Removes the list allocation on receive and the boxed fields on send | low | Blocks are fixed 24-byte shapes inside the buffer; materializing them buys nothing (docs/10#2 S4) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacketTest.kt` (113 lines): builds a two-block RR and checks header field round-trips. Note the upstream TODO: byte-exact serialization is not verified (RtcpRrPacketTest.kt:59). Add an `fixtures/rtcp/` RR datagram (one block) so the port can assert exact bytes where upstream does not.

## Open questions

- Does any client send RRs with a reportCount that exceeds the real buffer (malformed but type-valid)? The port should fail closed; upstream would throw. Decide the error taxonomy with the SRTCP boundary record.
