---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacket.kt
lang: kt
loc: 323
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: high
requirements: [R-mx-003]
touchpoints: [RTCP-FB, CCFB]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/TransportLayerRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
---

## Purpose

RFC 8888 congestion control feedback packet: PT 205, FMT 11. Per media SSRC it carries begin_seq, num_reports, and 2-byte per-packet entries (received flag, 2-bit ECN, 13-bit arrival-time offset in 1/1024 s), ending with a 32-bit compact-NTP report timestamp (RtcpFbPacket family). It is a faithful port of Chrome's `CongestionControlFeedback` (RtcpFbCcfbPacket.kt:37-46).

## In the system

This is a receive-side format: an endpoint (here, a remote peer or another bridge) reports which of our packets it got. `RtcpFbPacket.parse` routes FMT 11 here (RtcpFbPacket.kt:80). The only consumer in the main tree is `TransportFeedbackAdapter.processCongestionControlFeedback(RtcpFbCcfbPacket, ...)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt:244-247), and that overload has no caller: `GoogCcTransportCcEngine` only passes `RtcpFbTccPacket` (GoogCcTransportCcEngine.kt:91-110). Verified by grep: no `CcfbPacket` reference outside the adapter and this file in `jitsi-media-transform/src/main` or `jvb/src/main`. The parse path is therefore dead in the current tree; the adapter record's fact 9 says the same. The builder side has no main-tree caller at all: the bridge generates TCC feedback ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]), not CCFB.

## Behavior notes

1. Wire layout per the ASCII diagram (RtcpFbCcfbPacket.kt:211-237): 8-byte FB header, then per-SSRC blocks of (ssrc 4B, begin_seq 2B, num_reports 2B, 2B-per-report entries, 2-byte pad when odd count), then 4-byte report timestamp.
2. `EcnMarking`: kNotEct=0, kEct1=1, kEct0=2, kCe=3; `fromBits` throws on any other value (RtcpFbCcfbPacket.kt:48-64).
3. Entry encode: received = `0x8000 | ecn << 13 | ato`, not-received = 0 (RtcpFbCcfbPacket.kt:150-155). ATO is `min(1024 * offset_seconds, 0x1FFE)`; negative offsets encode 0x1FFF, over-range 0x1FFE (RtcpFbCcfbPacket.kt:177-194).
4. ATO decode: 0x1FFE maps to `MAX_DURATION`, 0x1FFF to `MIN_DURATION`, otherwise `ato / 1024` seconds (RtcpFbCcfbPacket.kt:196-205).
5. Parse is lazy (`LazyThreadSafetyMode.NONE`): packets we built are never re-parsed; only network-received ones pay it (RtcpFbCcfbPacket.kt:244-257, 257-311). Upstream states this rationale in the comment at 244-251.
6. Parse validates: at least 4 bytes for the timestamp (260-263), reports must not extend past the end (276-278), and the final position must equal the end exactly (306-308). Violations throw `IllegalArgumentException`/`IllegalStateException` (require/check).
7. Sequence numbers are reconstructed as `applySequenceNumberDelta(baseSeq, i)` (RtcpFbCcfbPacket.kt:283), so reports must be contiguous per SSRC; the builder asserts this (RtcpFbCcfbPacket.kt:144-149) and caps an SSRC block at 16384 reports (129-131).
8. `writeTo` requires the caller's buffer to be large enough (116-118) and asserts the size needs no padding (114). `build` adds padding anyway (168-174).

## Rust design

`struct RtcpFbCcfbPacket<'a>` borrowed view plus `parse() -> Result<CcfbReport, CcfbParseError>`; the laziness of fact 5 becomes explicit: parse on demand, which the enum dispatch already gives us. Types: `enum PacketInfo { Unreceived { ssrc, seq }, Received { ssrc, seq, ato_ticks: u16, ecn: EcnMarking } }`. Keep ATO as raw 13-bit ticks plus accessor methods instead of `Duration` values (facts 3-4): `MIN_DURATION`/`MAX_DURATION` sentinels become `Option<Duration>` or a named `OverRange` enum; the wire bytes stay identical. Builder mirrors fact 7's contiguity `check` as `debug_assert!` plus a typed error. Decision note: because both directions are dead in the main tree, port this last and gate it behind the adapter record's open question; dropping it would not break stock clients today, but keeping it preserves parity for RFC 8888-capable peers. Port it, at lower priority, with the CCFB test as the gate.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): the parse path is cold (no caller). Allocations upstream: one `PacketInfo` object per report (hundreds per feedback) plus the list (RtcpFbCcfbPacket.kt:280-300). Copies: none beyond the objects. Locks: none. Syscalls: none. At 10x scale: if this path ever activates, 16384 reports per SSRC block at one object each is the first cost.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrowed entry iterator yielding `PacketInfo` by value, no per-report heap object | Removes O(reports) allocations if the path activates | low | Entries are 2-byte fixed shape; an iterator over the buffer is exact (facts 1, 5) (docs/10#2 S1) |
| Keep raw ATO ticks; convert to Duration only in the adapter | Avoids Duration math per entry during parse | low | The adapter consumes offsets arithmetically (TransportFeedbackAdapter.kt:244-310); conversion at the edge is free |

## Tests and fixtures

Port `RtcpFbCcfbPacketTest.kt`; it covers encode/decode round trips, ECN values, and padding for odd report counts. Fixture `rtcp/ccfb.bin`: one multi-SSRC CCFB with mixed received/unreceived entries and an odd-count block. Risk: high is gated by this test plus fixture even though the path is currently dead (docs/11 section 3.1 rule 4).

## Open questions

- Whether any stock client or peer bridge actually emits FMT 11 toward a Jitsi bridge, and whether the Rust port wires `GoogCcTransportCcEngine` to accept it. Resolve with a browser/libwebrtc capture and the `GoogCcTransportCcEngine` port; until then the path stays dormant, matching upstream.
