---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt
lang: kt
loc: 44
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
---

## Purpose

Fills in the sender-info octet and packet counters of outgoing RTCP Sender Reports from the sender's real per-SSRC statistics. SRs synthesized by the bitrate controller carry placeholder counts; this node makes them truthful before SRTCP encryption. It also drops SRs for SSRCs the endpoint never sent RTP for.

## In the system

docs/02-media-plane.md:67 names `RtcpSrUpdater` as the SR half of the bridge's own RTCP generation (the bridge does not forward endpoint RTCP, docs/02-media-plane.md:122). `RtpSenderImpl` constructs exactly one, wired to its `OutgoingStatisticsTracker` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:142-144). The node sits in the outgoing RTCP pipeline, after the sender-SSRC setter and before the pcap writer, the sent-notifier, and SRTCP encryption (RtpSenderImpl.kt:201-217). The tracker counts every sent RTP packet per SSRC (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt:49-73) and serves the snapshot this node reads (OutgoingStatisticsTracker.kt:108). Upstream, the SRs originate in the bitrate controller's source projection, which already filters SRs of non-forwarded streams and notes that anything left is stripped here (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt:119-126).

## Behavior notes

1. `transform` handles only packets already typed `RtcpSrPacket`; every other packet passes through untouched (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt:30-32). Compound RTCP is not supported (upstream TODO, RtcpSrUpdater.kt:31).
2. If the tracker has no snapshot for the SR's sender SSRC, the SR is dropped: `transform` returns null (RtcpSrUpdater.kt:34-35). This is the "no RTP sent for this SSRC" filter.
3. Otherwise the sender-info packet and octet counts are overwritten in place from the snapshot; the tracker's `Int` counts are widened to the SR's `Long` fields (RtcpSrUpdater.kt:37-38).
4. `trace` executes the given lambda directly; the node adds no tracing of its own (RtcpSrUpdater.kt:43).

## Rust design

Not a trait object; a small function on the sender task: `update_or_drop_sr(sr: &mut RtcpSrPacket, stats: &SsrcStatsTable) -> bool`. The per-SSRC counters live next to it, owned by the endpoint's sender task (R-mx-006), so the snapshot read needs no lock. The two 4-byte sender-info fields are written in place inside the pooled buffer (docs/10-performance-playbook.md#2 S4). The SR wire format itself belongs to the `protocol`/`rtp` packet model record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]; this record only owns the count-substitution and drop rules.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) zero allocations; the node is a map lookup plus two field writes. (2) zero copies; fields are edited in place. (3) upstream takes the per-SSRC `statsLock` once per SR inside `OutgoingSsrcStats.getSnapshot` (OutgoingStatisticsTracker.kt:147-151); in the port the table is task-owned, so zero locks. (4) zero syscalls. (5) at 10x scale nothing changes: SRs arrive at RTCP-report rate, not RTP rate. (6) none of S1-S9 applies; this is a control-rate path, and the only cost worth removing (the snapshot lock) is removed by task ownership.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | per-SR work is two 4-byte writes; RTCP rate is far below RTP rate, so no packet-path technique applies (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: a search of the upstream test tree finds no dedicated `RtcpSrUpdater` test (unverified that none exists outside `jitsi-media-transform/src/test`). Add a Rust unit test at port time: one fake SR with a seeded stats table (counts updated, packet forwarded) and one SR with an unknown SSRC (dropped). No wire fixture needed; an SR can be built in code.

## Open questions

- Can the outgoing RTCP path ever produce compound packets that this node must see? The upstream TODO (RtcpSrUpdater.kt:31) says unsupported today. Resolve by grepping the SR creation sites in `jvb` source projection for compound assembly; until then the port handles single SR packets only.
