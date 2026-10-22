---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt
lang: kt
loc: 152
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTCP, REMB]
rust_crates: [tokio]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ScheduleExecutorServiceExtensions.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt]]"
---

## Purpose

Generates the receiver reports this endpoint sends upstream. Every 500 ms it snapshots per-SSRC receive statistics, builds RTCP RR report blocks (fraction lost, cumulative loss, extended highest seq, jitter, LSR, delay since last SR), and sends them together with any additional packets such as REMB (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt:57-70).

## In the system

Constructed in `RtpReceiverImpl` with the incoming statistics tracker and a supplier that appends `RemoteBandwidthEstimator.createRemb()` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:130-134). It is time-driven, not pipeline-driven, and runs on the background executor (RtcpRrGenerator.kt:58-63, 96-140). It listens on the shared notifier for incoming SRs (RtpReceiverImpl.kt:204). Its `rtcpSender` is the receiver-side sender lambda, which pushes into the sender pipeline (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:130-140). docs/02-media-plane.md:67 lists `RtcpRrGenerator` as the RR-generation feature and docs/02-media-plane.md:122 states the bridge generates its own RTCP per endpoint.

## Behavior notes

1. `rtcpPacketReceived` records, per sender SSRC, the compacted NTP timestamp of the last SR and its receive time (RtcpRrGenerator.kt:83-94).
2. `SenderInfo.getDelaySinceLastSr` returns the delay in 1/65536 s units, or 0 before any SR (RtcpRrGenerator.kt:47-55).
3. The work loop fires immediately at construction and reschedules itself every `reportingInterval = 500 ms` (RtcpRrGenerator.kt:79-81, 139, 143-147).
4. Per tick: snapshot active SSRCs; compute fraction lost against the previous snapshot stored in `SenderInfo`; update the snapshot; emit one `RtcpReportBlock(ssrc, fractionLost, cumulativePacketsLost, seqNumCycles, maxSeqNum, jitter, lastSrCompactedTimestamp, delaySinceLastSr)` per SSRC (RtcpRrGenerator.kt:98-120).
5. Report blocks are chunked at 31 per RR (the RFC 3550 count limit enforced by the rtp-crate builder), and the supplier's packets are appended (RtcpRrGenerator.kt:122-128; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt:70-77).
6. Zero packets: send nothing. One: send it bare. More: pack into `CompoundRtcpPacket.createWithMtu` (MTU 1500) and send each compound (RtcpRrGenerator.kt:130-138; CompoundRtcpPacket.kt:67-68).
7. Sender infos live in an LRU capped at `MAX_SSRCS = 1024` (RtcpRrGenerator.kt:73-77, 149-150).
8. An upstream TODO notes a race: `rtcpPacketReceived` can update a `SenderInfo` mid-tick because the map is synchronized per operation, not across the tick (RtcpRrGenerator.kt:86-88). `running` is a public mutable flag; setting it false stops the reschedule chain (RtcpRrGenerator.kt:71, 96-97, 139).

## Rust design

`RtcpRrGenerator` becomes a tick handler on the endpoint's timer (docs/10#2 S7: one timer wheel batches stats and RTCP generation): `fn on_tick(&mut self, now: Instant)` owning `HashMap<u32, SenderInfo>` (LRU 1024) and a snapshot cache. Because the SR listener and the tick run on the same endpoint task, the fact-8 race disappears by construction (R-mx-006). Report blocks build into a reusable `Vec<RtcpReportBlock>`; serialization writes RTCP bytes directly from the snapshot (crates/protocol RTCP types, docs/07 section 3). The 500 ms interval, 31-block chunking, MTU packing, and the LSR/delay units of facts 2-6 are wire-visible and port exactly. The additional-packet supplier stays a callback returning owned packets (REMB from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]'s sibling estimator).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): per tick the upstream code allocates a snapshot map, a block list, packet lists, and compounds (RtcpRrGenerator.kt:98-137) — two allocations per second per endpoint, not per packet; no data copies beyond serialization; one synchronized-map operation per SR received; no syscalls (send goes through the pipeline channel); at 10x scale (100 SSRCs, 4 RRs per tick) the cost is serialization bytes, which is inherent.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse the block vector and byte scratch buffer across ticks | Removes 2-4 allocations per endpoint per 500 ms | low | Docs/10#5 item 1; fixed-shape data rebuilt every tick |
| Serialize RR compounds into one pooled buffer per tick | One buffer copy instead of per-packet buffers before the encrypt node | low | Docs/10#2 S1/S4; upstream builds several packet objects that each hold backing buffers |

## Tests and fixtures

No dedicated upstream test (`tests_to_port` empty for this reason). Port acceptance: a fake-clock unit test covering facts 2, 4, 5, 6 (delay units 1/65536 s, fraction-lost delta, 31-block chunking, bare vs compound send) against `fixtures/rtcp/` SR and RR byte fixtures. Risk medium: the RR wire shape is client-visible statistics.

## Open questions

- The exact fraction-lost computation (`computeFractionLost`) lives in `IncomingSsrcStats`; read it when that record is written before porting fact 4. Currently `unverified` beyond the call site.
