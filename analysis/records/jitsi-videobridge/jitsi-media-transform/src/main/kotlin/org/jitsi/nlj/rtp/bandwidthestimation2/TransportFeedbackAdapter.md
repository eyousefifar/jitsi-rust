---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt
lang: kt
loc: 454
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: high
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc, RTCP]
rust_crates: [tracing]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapterTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SentPacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/IndexTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumber.kt]]"
---

## Purpose

Converts RTCP transport feedback into feedback-format-agnostic `PacketResult` vectors for the congestion controller. It keeps a send-time history keyed by transport-wide sequence number, tracks bytes in flight, and supports two wire formats: TWCC (`RtcpFbTccPacket`, draft-holmer-rmcat-transport-wide-cc-extensions-01) and RFC 8888 congestion control feedback (`RtcpFbCcfbPacket`) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt:82-90). It is "based loosely on" libwebrtc `transport_feedback_adapter` (Chromium 128), modified for Jitsi types and without network routes (TransportFeedbackAdapter.kt:45-50).

## In the system

`GoogCcTransportCcEngine` owns the only instance (GoogCcTransportCcEngine.kt:60) and drives three phases: `addPacket` when a packet enters the send path (GoogCcTransportCcEngine.kt:190), `processSentPacket` per sent packet (GoogCcTransportCcEngine.kt:206-216), and `processTransportFeedback` for each received TWCC RTCP packet, whose result feeds `networkController.onTransportPacketsFeedback` and the loss listeners (GoogCcTransportCcEngine.kt:91-110). This adapter is the feedback-ingestion half of R-mx-003 for the `GoogleCc2` engine (docs/02-media-plane.md#5; docs/07-rust-port-architecture.md#3.3 `bridge::bwe`). It depends on `RtpSequenceIndexTracker` for sequence unwrapping and on `PacketResult`/`SentPacket`/`TransportPacketsFeedback` (NetworkTypes.kt:118-200). The classic-engine counterpart is the `ClassicTransportCcEngine.kt` record at jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/.

## Behavior notes

1. `addPacket` records the packet (transport seq from the tcc tagger, size plus overhead, pacing info, SSRC and RTP seq, retransmission flag) and verifies the caller's unwrapped transport sequence number against its own `RtpSequenceIndexTracker` (`check`) (TransportFeedbackAdapter.kt:93-109).
2. History eviction on `addPacket`: entries older than `kSendTimeHistoryWindow = 60 s` are dropped; entries not yet acknowledged still count as in-flight until evicted, and their RTP-key mapping is removed (TransportFeedbackAdapter.kt:110-122, 43).
3. A `SsrcAndRtpSequenceNumber` map links (SSRC, RTP seq) to transport seq; retransmissions overwrite the mapping for the same key (TransportFeedbackAdapter.kt:123-127).
4. `processSentPacket` (130-166): feedback packets get a send time and, when new (not retransmits) and above `lastAckSeqNum`, enter the in-flight tracker; the returned `SentPacket` carries the data-in-flight snapshot. Allocation-only packets add to `pendingUntrackedSize` with out-of-order warnings.
5. In-flight accounting is strict: removal of never-registered bytes trips a `check`; removal is skipped for entries whose send time is infinite (63-80).
6. TWCC processing (173-242): a feedback-base-time offset is maintained per report (first arrival anchors it; a negative delta resets it with a warning). Per report packet: received packets get `receiveTime = currentOffset + cumulative delta` and leave the history; lost packets stay in history and are marked `reportedLost` (a Jitsi extension) (179-231).
7. Lookup misses count into `totalUnmatchedReports` and log; a history hit without a send time is an error and yields no result (199-199, 233-239, 358-365).
8. `retrievePacketFeedback` advances `lastAckSeqNum` to the newest seen transport seq, removing in-flight bytes for the whole skipped range; received packets are removed from both maps, lost packets are kept for possible later receipt (339-385).
9. RFC 8888 processing (244-310): report timestamps are compact-NTP deltas accumulated into `currentOffset` (negative deltas reset it); per (SSRC, RTP seq) lookup via the RTP map; ECN markings are surfaced and `transportSupportsEcn` is the AND of all markings being not-kNotEct; results are sorted by transport sequence number. No caller in the main tree invokes this path (verified by grep; only the TWCC branch exists in GoogCcTransportCcEngine.kt:91-110).
10. Output `TransportPacketsFeedback` carries feedback time, packet results, data in flight, and the ECN flag; empty result vectors produce `null` (322-337).
11. `getStatisitics` [sic] snapshots nine state fields for diagnostics JSON (409-443).

## Behavior facts feeding loss listeners

`previouslyReportedLost` on each result lets `GoogCcTransportCcEngine` fire `packetReceived(wasLost)` / `packetLost` for its loss listeners (TransportFeedbackAdapter.kt:59-61, 212-229; GoogCcTransportCcEngine.kt:100-110). This is a Jitsi addition over libwebrtc.

## Rust design

`struct TransportFeedbackAdapter` in `bridge::bwe`, synchronous, owned by the engine. Core types: `history: BTreeMap<i64, PacketFeedback>` (ordered range scans in fact 8 need order), `rtp_map: HashMap<(u32 u32), i64>` (only point lookups and removals; no ordered iteration — safe swap from `TreeMap`, TransportFeedbackAdapter.kt:118-127, 370-373, 379-385), `seq_unwrapper: RtpSequenceIndexTracker` (port of IndexTracker.kt), `in_flight: DataSize` accumulator with debug asserts for fact 5. `PacketFeedback` becomes an owned struct; `PacketResult` construction matches NetworkTypes.kt:161-179 including the Jitsi `previously_reported_lost` field. Time handling keeps the offset trackers of facts 6 and 9 verbatim — they define wire-visible receive times. The `check(unwrappedSeqNum == tccSeqNum)` (TransportFeedbackAdapter.kt:96-98) becomes `debug_assert!` plus a typed error path, because a desync would corrupt all later estimates. Statistics snapshot ports as a `#[derive(Serialize)]` struct for the diagnostics surface (S6-adjacent: hand-rolled, not serde_json on a hot path; snapshot is pull-based).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): `addPacket` and `processSentPacket` run per sent packet on the pacing path; feedback processing runs per RTCP report. Allocations upstream: two `TreeMap` inserts per packet plus `PacketResult` per feedback entry (TransportFeedbackAdapter.kt:125-127, 214-230). Copies: metadata only. Locks: none (the engine's `@Synchronized` sits at the caller). Syscalls: none. At 10x scale: history holds at most 60 s of packets; at high packet rates that is the memory driver — bounded but large.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| HashMap for the RTP-to-transport map (point lookups only) | Cheaper insert/remove per packet | low | Ordering never observed (TransportFeedbackAdapter.kt:118-127, 370-373); tree overhead is waste (docs/10#5 item 3) |
| Ring-indexed history instead of BTreeMap for transport seqs | O(1) per insert and range-clear vs O(log n) | medium | Transport seqs are contiguous and monotonic per stream (fact 1 check enforces sync); a `VecDeque` indexed by seq offset reproduces `subMap` semantics. Risk: reordering/holes must be handled like the 60 s eviction path (fact 2) — needs the ported test to gate |
| Reused `Vec<PacketResult>` buffer for feedback batches | Removes per-report vector growth | low | Reports arrive every ~25 ms per endpoint with dozens of entries; capacity reuse is free (docs/10#2 S1) |

## Tests and fixtures

Port `TransportFeedbackAdapterTest.kt`. Fixtures under `rtcp/`: a TWCC feedback packet with mixed received/lost/unsend entries (covers facts 6-8), and an RFC 8888 CCFB packet with ECN markings (covers fact 9) if that path is kept enabled. The risk: high gate is met by these tests plus fixtures.

## Open questions

- Whether the RFC 8888 path (fact 9) will be wired in the Rust port or left dormant as upstream; no main-tree caller exists today. Resolve at `bridge::bwe` module design; keeping it costs the CCFB parser only.
- The exact `PacedPacketInfo` cast in `addPacket` (`packet.probingInfo as? PacedPacketInfo`, TransportFeedbackAdapter.kt:104) implies the pipeline may carry a different probing-info type; confirm when the `GoogCcTransportCcEngine` record is written.
