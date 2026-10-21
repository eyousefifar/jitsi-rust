---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt
lang: kt
loc: 147
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTCP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTerminationTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSdesPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpXrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/UnsupportedRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/UnsupportedRtcpFbPacket.kt]]"
---

## Purpose

Ends the received-RTCP path. It walks the parsed compound packet's sub-packets, notifies all RTCP listeners of each one, forwards at most one selected sub-packet toward the conference, and drops the rest. It also strips receiver report blocks from a forwarded SR.

## In the system

`RtpReceiverImpl` builds it with the shared `rtcpEventNotifier` and places it on the SRTCP path after `CompoundRtcpParser`, as the last node before the packet handler (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:135, 269-271). The notifier's registered listeners are the RR generator and the REMB handler (RtpReceiverImpl.kt:204-205). This node implements docs/02-media-plane.md:122: received RTCP becomes internal events plus a narrowly forwarded subset, and the bridge generates its own RTCP per endpoint.

## Behavior notes

1. Forwardable types are PLI, FIR, and SR: "forwarded to the conference (where they will be routed to the other endpoint(s))" (RtcpTermination.kt:59-74).
2. Only one sub-packet is forwarded per compound. A second forwardable packet replaces the first, logs, and increments `numFailedToForward`; upstream notes a MultipleOutputNode would be needed otherwise (RtcpTermination.kt:48-52, 63-73).
3. Terminated-but-supported types: SDES, RR, NACK, BYE, TCC, REMB get no forwarding. XR is counted only (Chrome sends it during screenshare); unknown types log an info line (RtcpTermination.kt:76-100).
4. Every sub-packet is counted by class name and passed to `notifyRtcpReceived(packet, receivedTime)` (RtcpTermination.kt:102-104). A forwarded SR with report blocks is cloned without them: report blocks must not be relayed (RtcpTermination.kt:106-117).
5. If the forwarded packet uses a different buffer (the cloned-SR case), the original compound buffer is returned to the pool. A compound with nothing forwardable returns null: the whole packet is terminated (RtcpTermination.kt:120-129).
6. Stats expose per-type receive counts and `num_failed_to_forward` (RtcpTermination.kt:132-144).

## Rust design

Transformer node over the typed `CompoundRtcpPacket` from `crates/protocol`; the `when` becomes a `match` over the RTCP enum. Listener calls become events on the endpoint's RTCP event channel instead of a shared notifier object. Strip SR report blocks by truncating in place in the pooled buffer (length shrink plus report-count write) rather than cloning; that removes the buffer-pool swap of facts 6-7 with identical bytes. Keep the single-forwarded-packet rule of fact 2 as a documented invariant, logging and counting two-forwardable compounds exactly like upstream.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations: one cloned SR buffer only when report blocks are stripped, zero otherwise. Copies: that one clone, removable in place. Locks: listener dispatch runs inline on the pipeline thread (upstream TODO at RtcpTermination.kt:102); slow listeners must enqueue. Syscalls: none. At 10x scale: RTCP arrives per second per stream, not per packet. Techniques: S1, S4.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Truncate SR report blocks in place (length + report count) instead of cloning the packet | Removes one buffer clone and one pool return/alloc per forwarded SR with blocks | low | Report blocks are the tail of the SR; an in-place shrink is two writes (docs/10#2 S4) |
| Dispatch RTCP events through a bounded channel instead of synchronous listener calls | Keeps listener work off the packet pipeline thread | low | Upstream's own TODO warns slow listeners slow the pipeline (RtcpTermination.kt:102) (docs/10#2 S3) |

## Tests and fixtures

Port `RtcpTerminationTest.kt`: SR forwarded intact without report blocks, SR with report blocks stripped and the original buffer returned. Extend with PLI/FIR forwarding, replacement counting, terminated types notifying listeners without output, XR ignored. Fixtures (`fixtures/rtcp/`): compounds with SR+NACK, with two forwardable packets, and a REMB packet.

## Open questions

- Which listener consumes PLI/FIR events on the receive side (the send-side `KeyframeRequester` is per-sender), and whether stock clients send compounds with two forwardable packets. Resolve when porting `RtcpEventNotifier` wiring and with a capture fixture.
