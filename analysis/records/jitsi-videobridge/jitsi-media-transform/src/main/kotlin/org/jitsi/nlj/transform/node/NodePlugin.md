---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt
lang: kt
loc: 34
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: adapt
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/PayloadVerificationPlugin.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/BufferTracePlugin.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
---

## Purpose

Declares the observer interface that can watch a packet move between any two nodes of any pipeline: `observe(after: Node, packetInfo: PacketInfo)`. It exists for debugging cross-stage invariants, for example verifying that a packet's payload bytes do not change when they must not.

## In the system

`Node` keeps a static mutable `plugins` set; `Node.next` runs every plugin between a stage's processing and the next stage (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:106-120, 140-144). The only production plugin is `PayloadVerificationPlugin`, installed globally by `Node.enablePayloadVerification`, which pairs with `PacketInfo`'s payload-verification strings (Node.kt:146-158; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:262-269). `BufferTracePlugin` in the same debug package uses this machinery (`RtpPacketTraceNode` is an ObserverNode, not a plugin) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/BufferTracePlugin.kt).

## Behavior notes

1. The interface has one method, `observe(after: Node, packetInfo: PacketInfo)`, where `after` is the stage that just processed the packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt:27-34).
2. Plugins are global to the process (one static set for all pipelines) and off by default: `PLUGINS_ENABLED` starts false and `next` checks it before iterating the set (Node.kt:140, 106-111).

## Rust design

Adapt into one optional debug hook in the pipeline executor: `Option<&dyn PacketObserver>` consulted between stages, compiled to nothing in release unless the `debug-pipeline` feature is on (the executor design lives in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]). `PayloadVerificationPlugin` becomes a feature-gated observer comparing payload digests against `PacketInfo`'s verification slot; the failure counter it publishes feeds the same stats surface (Node.kt:313-320). Process-global mutable state becomes an executor field, so tests run observers without cross-test leakage. Change that is safe: per-pipeline instead of global registration is invisible to wire behavior — plugins are debug-only upstream (fact 2).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Feature-gated observer slot instead of a per-hop static set check | Removes the `PLUGINS_ENABLED` branch and set iteration from every hop in production builds | low | docs/10#2 S1: the check runs once per stage per packet (~12x per packet) to guard a debug-only path |

Checklist (docs/10-performance-playbook.md#5): the interface itself allocates nothing; the cost is the guard branch on every hop, covered above. No copies, locks, or syscalls.

## Tests and fixtures

No upstream test exercises `NodePlugin` directly; payload verification is asserted indirectly through the debug tooling. The Rust port should get one feature-gated test: run a packet through a pipeline with the verification observer installed and assert it detects an intentional mid-pipeline payload corruption. No fixtures needed. `decision: adapt` with empty `tests_to_port`: no upstream test exists for this interface.

## Open questions

none
