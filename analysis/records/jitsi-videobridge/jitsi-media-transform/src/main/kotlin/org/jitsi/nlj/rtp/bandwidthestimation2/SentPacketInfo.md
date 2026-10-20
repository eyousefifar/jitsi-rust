---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SentPacketInfo.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SentPacketInfo.kt
lang: kt
loc: 37
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
---

## Purpose

Two tiny data holders for the bwe2 send-side bookkeeping, "based loosely on" libwebrtc `sent_packet` stripped to the fields the Jitsi port needs (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SentPacketInfo.kt:21-37). `PacketInfo` says whether a packet counts for feedback or allocation and how big it is; `SentPacketInfo` adds the transport-wide packet id and send time. No logic.

Name collision to mind: this `PacketInfo` is local to the bwe2 package and is not `org.jitsi.nlj.PacketInfo` (the pipeline packet wrapper) (SentPacketInfo.kt:27-31).

## In the system

`GoogCcTransportCcEngine` builds a `SentPacketInfo` per sent packet (packet id, send time, and the three `PacketInfo` flags) and hands it to `TransportFeedbackAdapter.processSentPacket` (GoogCcTransportCcEngine.kt:206-216). The adapter branches on `includedInFeedback`/`packetId` versus `includedInAllocation` and accumulates untracked sizes (TransportFeedbackAdapter.kt:130-166). This sits on the per-sent-packet control path, not the media path.

## Behavior notes

1. `PacketInfo` defaults: not in feedback, not in allocation, zero size (SentPacketInfo.kt:27-31).
2. `SentPacketInfo` defaults: `packetId = -1` (no transport sequence number), `sendTime = NEVER` (SentPacketInfo.kt:33-37).
3. The fields are mutable in place; the adapter mutates nothing on this type but reads all five fields (TransportFeedbackAdapter.kt:130-166).

## Rust design

Port as one `#[derive(Clone, Copy)] struct SentPacketInfo { packet_id: i64, send_time: Instant, included_in_feedback: bool, included_in_allocation: bool, packet_size_bytes: u64 }`, inlining the `PacketInfo` fields to avoid the nested name collision with `bridge::PacketInfo`. `packetId = -1` becomes `packet_id: Option<u64>` (a transport sequence number is never negative) and `NEVER` becomes `Instant` sentinel helpers shared with the other bwe2 ports. Decision stays `port`: the shape is observable through `processSentPacket` behavior.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): this is a plain value built once per sent packet on the pacing path. Allocations: one object per packet upstream (GoogCcTransportCcEngine.kt:206). Copies: field copies only. Locks/syscalls: none. At 10x scale: nothing breaks.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Copy` struct, no heap object per sent packet | Zero allocation on the per-packet pacing callback | low | Fixed-shape data built and dropped immediately; heap churn is pure waste (docs/10#2 S1) |

## Tests and fixtures

No dedicated upstream test file exists (verified against the bwe2 test directory listing). `tests_to_port` is therefore empty; behavior of these fields is pinned by `TransportFeedbackAdapterTest.kt`, which is ported with the [TransportFeedbackAdapter.kt](TransportFeedbackAdapter.md) record. No fixtures needed.

## Open questions

none
