---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt
lang: kt
loc: 104
kind: source
priority: 0
target: bridge
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTCP, NACK, RTX]
rust_crates: [bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["rtcp/"]
subsystem: media.rtcp
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacket.kt]]"
---

## Purpose

Serves incoming NACKs for media this endpoint sent: looks each missing sequence number up in the outgoing packet cache and re-sends the cached packet on the RTX pipeline. Skips re-sends that are too soon after the original send relative to RTT (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt:34-42).

## In the system

Constructed in `RtpSenderImpl` with the outgoing `PacketCacher`'s cache and the RTX pipeline root, and registered on the transceiver's shared `RtcpEventNotifier` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:196-198). Received NACKs reach it because `RtcpTermination` notifies every sub-packet of a decrypted compound (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:77-104). RTT comes from `EndpointConnectionStats` through `RtpSenderImpl.onRttUpdate` (NackHandler.kt:42, 93-95; wiring RtpSenderImpl.kt:245-249). Re-sent packets enter `RetransmissionSender` which rewrites them to the RTX payload type and SSRC (RetransmissionSender.kt:39-69). docs/02-media-plane.md:66-67 lists NACK handling (PacketCacher + RetransmissionRequesterNode) and RTX as receive/send pair features.

## Behavior notes

1. `rtcpPacketReceived` filters to `RtcpFbNackPacket`; everything else is ignored (NackHandler.kt:51-55).
2. For each missing sequence number: cache hit gives a container; the re-send condition is unknown RTT (`currRtt == -1.0`) or `delay >= min(rtt * 0.9, rtt - 5)` ms, where delay is since the packet was added to the cache (NackHandler.kt:57-71).
3. A re-sent packet has its cache timestamp refreshed (so a later NACK re-evaluates the delay) and is counted as retransmitted (NackHandler.kt:74-76).
4. A skipped packet's buffer is returned to the pool; the packet is dropped for this NACK but stays cached (NackHandler.kt:77-79).
5. A cache miss only increments a counter; nothing is sent (NackHandler.kt:81-84).
6. Re-sent packets are wrapped in `PacketInfo` with `packetOrigin = PacketOrigin.Retransmission` and pushed to the RTX output pipeline (NackHandler.kt:86-90).
7. Counters: nacks received, nacked packets, retransmitted, not-resent-due-to-delay, cache misses. The stats block publishes `num_nack_packets_received` from the `numNackedPackets` counter, not `numNacksReceived` (NackHandler.kt:97-102) — an upstream copy-paste the port should not reproduce. The cache holds only video packets, 500 per SSRC (PacketCache.kt:28-37).

## Rust design

`NackHandler { cache: PacketCache, rtx_out: mpsc::Sender<PacketInfo>, rtt_ms: Option<f64>, counters }` owned by the endpoint send task; `on_nack(&mut self, nack: &RtcpFbNackPacket, now: Instant)`. The notifier fan-out of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpListener.java]] becomes an enum dispatch or small trait-object list on the endpoint; no cross-thread locks (R-mx-006). Buffers move by ownership into and out of the cache (docs/10#2 S1): a skipped re-send returns the handle to the pool instead of upstream's explicit `BufferPool.returnBuffer` (fact 4). Port the delay condition of fact 2 exactly, including the unknown-RTT case; keep `min(rtt*0.9, rtt-5)` as written.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): per NACK the upstream code allocates one `mutableListOf` plus one `PacketInfo` per re-sent packet (NackHandler.kt:62, 86-89); no data copies (packets stay in pool buffers); no locks in this class; no syscalls; at 10x scale a NACK storm on one SSRC costs cache lookups plus RTX sends, and the delay rule (fact 2) is the guard.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Iterate missing seq-nums without the intermediate list; send each cached packet as found | Removes one Vec allocation per NACK and one pass | low | Docs/10#5 item 1: per-packet allocation on the retransmit path; the list serves no ordering requirement (NackHandler.kt:62-90) |
| Pool-owned buffers for skipped re-sends instead of explicit return calls | Removes a class of use-after-return bugs | low | Docs/10#2 S1 ownership discipline; upstream must hand the buffer back manually (NackHandler.kt:78) |

## Tests and fixtures

No dedicated upstream unit test exists (`tests_to_port` empty for this reason). Port acceptance: a unit test over a pre-filled cache exercising facts 2-6 (re-send, skip, miss, RTT unknown) plus a `fixtures/rtcp/` NACK packet to verify parse of `missingSeqNums` against the rtp-crate wire format. This satisfies `risk: medium`.

## Open questions

- Whether `updateTimestamp` on re-send (fact 3) affects later delay decisions in observed deployments, or whether the initial-add time is what upstream intended to keep. Resolve by reading `PacketCache` tests in the rtp cache module when that record is written.
