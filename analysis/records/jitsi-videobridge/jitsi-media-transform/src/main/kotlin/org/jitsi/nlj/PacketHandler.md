---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt
lang: kt
loc: 81
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeStatsProducer.kt]]"
---

## Purpose

Defines the single-method packet-processing interface (`processPacket(PacketInfo)`) that every stage of the nlj pipelines implements or consumes. Also provides `StatsKeepingPacketHandler`, a template superclass that counts packets and bytes and timestamps first/last arrival before delegating to the subclass.

## In the system

`Node` extends `PacketHandler`, so the whole pipeline tree processes packets through this type (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:48). `RtpReceiver` and `RtpSender` are the only `StatsKeepingPacketHandler` subclasses; they seal `processPacket` and expose `doProcessPacket` to implementations (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt:26-27; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt:34-35). `RtpReceiverImpl` overrides `doProcessPacket` to run the node tree (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:287). The stats feed `NodeStatsBlock` for debug state and endpoint statistics.

## Behavior notes

1. `PacketHandler` has one method, `processPacket(packetInfo: PacketInfo)`; no return value — drops are silent unless the handler records them (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt:22-27).
2. `StatsKeepingPacketHandler.processPacket` is `final`: it increments `packetsReceived`, adds `packetInfo.packet.length` to `bytesReceived`, stamps `firstPacketReceivedTime` once and `lastPacketReceivedTime` always, then calls the abstract `doProcessPacket` (PacketHandler.kt:35-45). The design comment says the final modifier guarantees no subclass bypasses the counting (PacketHandler.kt:48-54).
3. Time source is `System.currentTimeMillis()`, read once per packet (PacketHandler.kt:36).
4. `Statistics` exposes `received_packets`, `received_bytes`, `received_duration_ms` (last minus first), and `received_bitrate_mbps` derived from bytes and duration (PacketHandler.kt:61-80).

## Rust design

In `bridge::pipeline` (docs/07-rust-port-architecture.md#4), the packet stage trait is `fn process_packet(&mut self, pkt: &mut PacketInfo)`; the chain is a static `Vec` of stages on the endpoint task, so dispatch is static and ordered per endpoint (R-mx-006). The stats wrapper becomes a `PacketStats { packets: u64, bytes: u64, first_ms: Option<u64>, last_ms: u64 }` updated inline in the receiver/sender loop — Rust needs no inheritance to guarantee the counting: the loop structure makes the bypass impossible. Replace `System.currentTimeMillis()` per packet with the pipeline's already-captured tick timestamp, passed down in `PacketInfo::received_time` or the stage context. The stats block maps to `metrics` counters plus a snapshot struct for the debug/REST surface (R-mx-010 consumers read it; the surface itself is another record's scope).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) no allocation; (2) no copies; (3) no locks; (4) no syscalls. One wall-clock read per packet (fact 3). (5) At 10x scale the read is the only cost; a `clock_gettime` vDSO call per packet is measurable at millions of packets per second. (6) Technique: none of S1-S9 directly; the clock-read removal is checklist item 1-3 discipline.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse the timestamp captured at queue entry instead of reading the wall clock in the stats wrapper | Removes one syscall-equivalent clock read per packet on both receive and send paths | low | docs/10#5 item 1: the timestamp already exists in `PacketInfo.receivedTime`; reading the clock again is duplicate work |

## Tests and fixtures

No dedicated upstream test. `decision: port` with reason: two small types whose behavior is covered by the receiver/sender harness tests (`RtpReceiverNoNewBufferTest`, `RtpSenderHarness` users) and by stats assertions in node tests. No fixtures.

## Open questions

- none
