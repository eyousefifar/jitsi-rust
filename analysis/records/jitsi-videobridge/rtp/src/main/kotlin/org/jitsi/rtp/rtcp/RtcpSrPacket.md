---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt
lang: kt
loc: 233
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTCP SR, RTCP report block]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
---

## Purpose

Parses and builds the RTCP sender report (PT 200, RFC 3550 section 6.4.1): 8-byte header block, a 20-byte sender-info block (NTP MSW/LSW, RTP timestamp, packet count, octet count), then `reportCount` report blocks. The bridge receives endpoint SRs, mutates sender-info counters on its own outbound SRs, and derives LSR/RTT from them (docs/02-media-plane.md:67, 120-122).

## In the system

`RtcpPacket.parse` constructs it for type 200 (RtcpPacket.kt:88). `RtcpTermination` forwards an inbound SR to the conference and, before forwarding, strips its report blocks with `cloneWithoutReportBlocks` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:58-63, 106-114). `RtcpSrUpdater` rewrites `sendersOctetCount` and `sendersPacketCount` in place per sent SR (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt:37-38). `RtcpRrGenerator` records `senderSsrc` and `compactedNtpTimestamp` per received SR to fill LSR in its RRs (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt:86-91). `EndpointConnectionStats` keys SR sent-times on `compactedNtpTimestamp` for RTT (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt:105-123). The Octo `Relay` collects report block SSRCs (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:918).

## Behavior notes

1. Offsets: sender info at 8 (`SENDER_INFO_OFFSET = RtcpHeader.SIZE_BYTES`), report blocks at 28 (`REPORT_BLOCKS_OFFSET`); sender-info block is 20 bytes (RtcpSrPacket.kt:40-47, 196-200).
2. `senderInfo` is an inner class reading and writing the buffer in place; NTP MSW/LSW are read-only, the RTP timestamp and both counters are writable (RtcpSrPacket.kt:170-181).
3. `compactedNtpTimestamp` keeps the middle 32 bits of the 64-bit NTP time: low 16 of MSW, high 16 of LSW (RtcpSrPacket.kt:183-193, citing RFC 3550 section 4). This is the LSR value report blocks echo back.
4. `reportBlocks` lazily parses `reportCount` blocks at 24-byte stride (RtcpSrPacket.kt:146-150). No bounds tie to packet length (same gap as the RR record).
5. `cloneWithoutReportBlocks` rebuilds the SR with reportCount 0 and the same sender info through the builders, allocating a fresh buffer (RtcpSrPacket.kt:154-166).
6. Builder caps report blocks at 31 (RtcpSrPacket.kt:209-211); size is `8 + 20 + n*24`; `writeTo` sets type 200, reportCount, and the words-minus-one length field (RtcpSrPacket.kt:213-232; RtpUtils.kt:27-32).
7. `SenderInfoBuilder.setNtpFromJavaTime` converts wall-clock millis to NTP: MSW = seconds + 2208988800, LSW = `ms * 2^32 / 1000` (RtcpSrPacket.kt:80-85, 96). Used by test scaffolding that fabricates SRs (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/vp9/Vp9AdaptiveSourceProjectionTest.kt:1575).
8. `senderInfo` and the inner `SenderInfo` fields are `val`s initialized at first construction of the wrapper (RtcpSrPacket.kt:144, 171-172): values snapshot at first access; later buffer edits are visible only through the writable properties (fact 2), not through MSW/LSW.

## Rust design

`struct RtcpSrPacket<'a> { buf: &'a [u8] }` with `sender_ssrc()`, `sender_info() -> SenderInfoView`, and `report_blocks()` iterator; a `&mut [u8]` view variant exposes the in-place counter writes `RtcpSrUpdater` needs (fact 2). `fn without_report_blocks(&self, out: &mut Vec<u8>)` rebuilds with reportCount 0 (fact 5) writing into a pooled buffer. Owned builder mirrors facts 6-7, including the exact NTP epoch constant 2208988800 and the LSW scaling. Keep fact 3's compaction bit-exact; RTT measurement across components depends on it. The fact-8 snapshot quirk disappears naturally: Rust accessors always read the current buffer.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): parse allocates the inner SenderInfo wrapper and a list plus one object per report block; `cloneWithoutReportBlocks` allocates a fresh buffer per forwarded SR (RtcpSrPacket.kt:154-166). Copies: clone copies the sender-info prefix only (28 bytes). No locks, no syscalls. At 10x scale: SRs arrive per sending endpoint per interval, plus one generated SR per receiving SSRC per interval; still small against the RTP path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Strip report blocks by writing a 0 count into a copied 28-byte prefix instead of a full builder rebuild | Cuts the per-forwarded-SR rebuild to one small copy | low | The forwarded SR needs header plus sender info only (fact 5 output has no blocks); the bytes are identical |
| Zero-copy parse with borrowed blocks and in-place counter writes | Removes per-block allocation on receive and on update | low | `RtcpSrUpdater` already edits the shared buffer in place (RtcpSrUpdater.kt:37-38); the port keeps that discipline (docs/10#2 S4) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacketTest.kt` (228 lines): build from buffer and from builder, byte-exact `srPacketData` expectations (lines 62-77), report block round-trips. Add an `fixtures/rtcp/` SR compound sample since real endpoint SRs flow through termination and stats. The behavior contract with `RtcpSrUpdater` (counter rewrite) is covered by that record's tests, not here.

## Open questions

- `RtcpTermination` strips report blocks before forwarding an SR upstream because bridge report blocks would confuse remote receivers (RtcpTermination.kt:108-113 comment context). Confirm the forwarding-direction rationale (endpoint-to-conference) with the RtcpTermination record review, and mirror it in the port's send path.
