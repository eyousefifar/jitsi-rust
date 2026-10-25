---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt
lang: kt
loc: 505
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-004, R-mx-006]
touchpoints: [RTCP-FB, transport-cc]
rust_crates: [bytes]
perf_items: 3
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/LastChunk.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/TransportLayerRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
---
## Purpose

Transport-cc (TWCC) feedback packet, draft-holmer-rmcat-transport-wide-cc-extensions-01 section 3.1: PT 205, FMT 15. The builder turns a stream of (transport seq, arrival time) into a chunk-encoded status vector with per-packet receive deltas; the parser decodes that vector back into `PacketReport`s. It is a direct port of libwebrtc `TransportFeedback` (RtcpFbTccPacket.kt:63-72). This is the wire format R-mx-003 names as "transport-cc feedback" (docs/04-protocol-reference.md:130; docs/02-media-plane.md:69).

## In the system

Build side: `TccGeneratorNode.buildFeedback` creates a builder per 100 ms window, feeds every in-window arrival with `AddReceivedPacket`, and flushes+restarts when it returns false (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt:171-199). Parse side: `RtcpFbPacket.parse` routes FMT 15 here (RtcpFbPacket.kt:79); `ClassicTransportCcEngine.tccReceived` consumes reports against its send-time history (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:103-114; the wave-6 record flags that engine's 1000-entry history as the consumer of these packets), and `GoogCcTransportCcEngine` feeds the packet to `TransportFeedbackAdapter.processTransportFeedback` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:91-110). `RtcpTermination` passes TCC through to listeners (RtcpTermination.kt:76-80).

## Behavior notes

Builder (`RtcpFbTccPacketBuilder`, lines 77-241):

1. `SetBase` records the base sequence and folds the reference time into 24-bit ticks: `(micros % kTimeWrapPeriod) / kBaseScaleFactor`, where a tick is 64 ms (RtcpFbTccPacket.kt:106-110, 473-477).
2. `AddReceivedPacket` unwraps the arrival timestamp against `last_timestamp_` using the 2^24-tick wrap period, rounds the delta to 250 us ticks with half-tick biasing (119-125), and returns false when the delta does not fit i16 (127-131) — the caller then starts a new feedback packet.
3. Out-of-order or duplicate sequences return false; skipped sequences are filled with delta-size 0 (not-received) entries in a loop (132-144).
4. Delta size is 1 byte for ticks 0..255, else 2 bytes (145); the byte-length choice is wire-visible.
5. `AddDeltaSize` enforces two budgets: at most `kMaxReportedPackets` (0xFFFF) entries and a 1200-byte packet cap (`kMaxSizeBytes`), charging a 2-byte chunk cost when a new chunk opens (159-185, 460-464). The cap exists to fit an MTU.
6. `writeTo` writes the RTCP header without the padding bit: "padding is held 'internally' in the TCC FCI" (194-202). Chunk list first, then `EncodeLast`, then 1- or 2-byte deltas in report order, then zero padding (210-234).
7. `clear()` resets `num_seq_no_` and `size_bytes_` but leaves `packets_`, `encoded_chunks_`, and the chunk state untouched (237-240). Unverified upstream caller; the Rust port should make reset total or drop the method. — blocker: needs live observation or the referenced external source
8. The builder keeps every `ReceivedPacketReport` in a list while accumulating (104, 150); memory grows with the 0xFFFF-entry cap.

Parser (`RtcpFbTccPacket`, lines 290-505):

9. All field parsing is lazy (`LazyThreadSafetyMode.NONE`): only network-received packets pay; built ones never touch it (296-314). Only `feedbackSeqNum` is parsed eagerly (432).
10. Chunk walk: read 2-byte chunks until `delta_sizes.size >= status_count`, throwing on buffer overrun (325-336). Each chunk goes through `LastChunk.Decode` + `AppendTo` ([[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/LastChunk.kt]]).
11. `encoded_chunks_.dropLast(1)` at line 338 discards its result: it does not mutate, unlike libwebrtc's `pop_back()`. Behavior-neutral today because the parsed chunk list is private and unused after parse, but it is a port bug to not replicate. Verified against the Kotlin semantics of `dropLast`.
12. Deltas: size 0 adds `UnreceivedPacketReport`; size 1 reads an unsigned byte; size 2 reads a signed short; size 3 throws (343-375). `last_timestamp_` accumulates in ticks.
13. If the packet carries no deltas (length check at 348), every nonzero size becomes a received report with delta 0 (376-387). This matches libwebrtc's tolerance of delta-less feedback.
14. `GetBaseDelta` compensates reference-time wraparound by comparing against +/- `kTimeWrapPeriod` (438-447); `ClassicTransportCcEngine` uses it to anchor its clock rebasing (ClassicTransportCcEngine.kt:108-114).

## Rust design

Split like upstream: `RtcpFbTccPacketBuilder` and a `TccFeedback<'a>` borrowed view.

- Builder: `struct TccBuilder { base_seq: u16, base_time_ticks: u32, last_chunk: LastChunk, encoded_chunks: Vec<u16>, packets: Vec<Report> }`. The chunk count is bounded by the byte cap: at most (1200 - 20) / 2 = 590 chunks, so reserve once. `add_received_packet(&mut self, seq: u16, at: Instant) -> bool` ports facts 2-5 verbatim, including the false-return contract that drives TccGeneratorNode's flush-and-restart. Time math stays in integer ticks (u32 micros) to keep `Instant` conversions at the edges.
- Parser: `parse(buf) -> Result<TccFeedback, TccParseError>` runs the fact 10-13 walk over the borrowed buffer, yielding `PacketReport { seq: u16, delta_ticks: Option<i16> }` by value from an iterator; no `TccMemberData` struct, no per-report allocation. Keep lazy semantics by parsing only in the RTCP-listener path (fact 9). Reproduce fact 13's delta-less tolerance and fact 12's size-3 error.
- Constants port verbatim: 250 us delta unit, 64 ms base unit, 1200-byte cap, 0xFFFF entry cap, 20-byte header (457-483).
- The 1200-byte cap bounds per-packet work; the entry count is separately capped at `kMaxReportedPackets` (0xFFFF, fact 5), so the parse path must stream rather than materialize to stay allocation-free.
- Errors: the two upstream `Exception("Buffer overflow...")` sites (329, 351) and the size-3 error (371) become one typed `TccParseError` enum; a malformed packet must never panic the pipeline (R-mx-006).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): the build path runs per received RTP packet (`AddReceivedPacket` via TccGeneratorNode's ordered per-endpoint queue, R-mx-006); the parse path runs per received feedback (~every 100 ms per sender, plus browser TWCC which can be every 30-80 ms). Allocations upstream: one `ReceivedPacketReport` per reported packet on both sides, plus list growth (104, 150, 321, 354-386). Copies: buffer access is in place. Locks: none. Syscalls: none. At 10x scale (100+ endpoints): report allocation is the first cost; the 1200-byte cap bounds per-packet work, so CPU is O(reports) and reports scale with packet rate.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Allocation-free parse: iterator over reports by value from the borrowed buffer | Removes O(reports) heap objects per feedback packet; hundreds per sender per second at scale | low | Reports are 3-byte logical entries; the chunk walk already streams (fact 10) (docs/10#2 S1, S4) |
| Tick-domain time math (i64 micros/u32 ticks) instead of `Instant`/`Duration` objects | Removes per-report object math on the receive path | low | Facts 2 and 12 are pure integer arithmetic upstream too; objects are a Kotlin artifact |
| Preallocated builder report buffer reused across windows (TccGeneratorNode owns it) | Removes per-window Vec growth | low | One builder per endpoint per 100 ms window (TccGeneratorNode.kt:171-199); capacity is bounded by the 1200-byte cap (fact 5) (docs/10#2 S1) |

## Tests and fixtures

Port `RtcpFbTccPacketTest.kt` wholesale: it covers build/parse round trips, run-length and symbol-list chunks, wraparound, gap filling, the 1200-byte cap, and delta-less packets. This test is the acceptance gate for [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/LastChunk.kt]] as well. Fixture `rtcp/tcc.bin`: a browser-generated TWCC feedback packet with mixed chunks and 1- and 2-byte deltas. Risk: high is gated by this test plus fixture (docs/11 section 3.1 rule 4).

## Open questions

- Fact 7 (`clear()` leaving stale state) has no main-tree caller (unverified: grep finds none). Resolve by checking upstream git history; the Rust port likely drops the method. — blocker: needs live observation or the referenced external source
- Whether `ClassicTransportCcEngine`'s 1000-entry history window can ever miss reports that TCC re-reports later; the engine record owns that question. This file only guarantees the wire decode.
