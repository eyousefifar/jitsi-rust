---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/RtpPacketTraceNode.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/RtpPacketTraceNode.kt
lang: kt
kind: source
loc: 30
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: drop
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
---

## Purpose

A one-line packet printer for ad hoc debugging. As an `ObserverNode` it prints the SSRC and sequence number of every RTP packet passing a chosen pipeline point, tagged with a caller-supplied location string.

## In the system

It is a generic `ObserverNode` like the pcap taps (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:453-460). No main-tree or test code constructs it (grep over `jitsi-media-transform` and `jvb` sources found no usage); developers insert it into a pipeline by hand when tracing. That absence is unverified only in the sense that no registration exists anywhere in the tree.

## Behavior notes

1. `observe` casts the packet to `RtpPacket` unchecked (`packetAs`, an unchecked cast helper) and prints `<where>: RTP packet <ssrc> <sequenceNumber>` to stdout (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/RtpPacketTraceNode.kt:23-27; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:197).
2. The node name is `RtpPacketTraceNode@<where>` (RtpPacketTraceNode.kt:23).

## Rust design

Drop this class. Reason: it is unwired debug scaffolding with no wire-visible behavior, and the equivalent diagnostic is a `tracing::trace!` call with the SSRC and sequence number, which the pipeline runner or any stage can emit under a per-stage span. A dedicated node type buys nothing in a Rust enum pipeline. No port, no test, no fixture.

## Performance opportunities

None applies: the node is never constructed in running code (docs/10-performance-playbook.md#5, checklist item 6).

## Tests and fixtures

None. Nothing to port (see Rust design).

## Open questions

- none
