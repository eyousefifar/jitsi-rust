---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt
lang: kt
loc: 44
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt]]"
---

## Purpose

Pipeline adapter that feeds every received video RTP packet's (SSRC, sequence number) into the NACK-generating `RetransmissionRequester`. All logic — gap detection, request rate limits, scheduled NACK sending — lives in `RetransmissionRequester.kt`; this node only forwards observations and lifecycle.

## In the system

`RtpReceiverImpl` constructs it with the RTCP sender and a background scheduler, and places it on the video path after `DuplicateTermination` and before the padding-only discarder (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:136, 250-252). The order matters: duplicates are removed first, so the requester sees each sequence number once and does not request retransmission of packets it already holds. Docs/02-media-plane.md:112 lists this node as the NACK generator of the receive pipeline.

## Behavior notes

1. It is an observer node: packets are never modified or dropped (RetransmissionRequesterNode.kt:30, 33-36).
2. Per packet it calls `RetransmissionRequester.packetReceived(ssrc, sequenceNumber)` (RetransmissionRequesterNode.kt:33-36).
3. `stop` stops the wrapped requester, which cancels each per-SSRC scheduler task and clears them (RetransmissionRequesterNode.kt:38-41; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt:66-71).
4. `trace` runs the closure immediately; no tracing here (RetransmissionRequesterNode.kt:43).

## Rust design

The adapter disappears into the pipeline closure: the receive task calls `retransmission_requester.packet_received(ssrc, seq)` inline. Port `RetransmissionRequester` itself from its own record. The scheduler-backed request tasks become `tokio` timer futures on the endpoint task or a small shared timer wheel (S7), not a dedicated `ScheduledExecutorService` per endpoint.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations, copies, locks, syscalls: none added by this file beyond what the wrapped class does. At 10x scale nothing in this file grows. Technique: none applies beyond the wrapped record's own opportunities; the adapter is a function call.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | This file is a two-line delegation; all hot-path cost lives in `RetransmissionRequester.kt` and is covered there |

## Tests and fixtures

`decision: port` without `tests_to_port`: the node has no upstream unit test. Cover it in the receive-pipeline integration test: drop a packet, verify exactly one NACK for the gap and none for duplicates (order after `DuplicateTermination`).

## Open questions

none
