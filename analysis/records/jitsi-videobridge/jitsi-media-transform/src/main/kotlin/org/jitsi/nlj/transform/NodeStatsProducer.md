---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeStatsProducer.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeStatsProducer.kt
lang: kt
loc: 22
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: adapt
risk: low
requirements: [R-mx-010]
touchpoints: [RTP, RTCP]
rust_crates: [serde, metrics]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt]]"
---

## Purpose

Declares the one-method stats interface `getNodeStats(): NodeStatsBlock`. Any pipeline object that can report counters implements it, so debug state and the stats JSON can be collected uniformly from heterogeneous objects.

## In the system

`Node` implements it, which makes every stage in both pipelines a stats producer (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:48). `StatsKeepingPacketHandler.Statistics` and the util `PacketCache` implement it too (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt:66; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketCache.kt:25-27). Consumers call it only off the hot path: `NodeStatsVisitor` during debug-state rendering (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt:55-60) and the pipeline stats aggregations in `RtpReceiverImpl` and `RtpSenderImpl` (RtpReceiverImpl.kt:314-320).

## Behavior notes

1. The interface has exactly one method, `getNodeStats(): NodeStatsBlock`; there is no reset, no naming, and no lifecycle (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeStatsProducer.kt:20-22).
2. Implementations are expected to build a fresh `NodeStatsBlock` per call; callers aggregate or serialize it (unverified: no implementation was found that mutates and returns a stored block; `StatsKeepingNode.getNodeStats` builds a new one, Node.kt:218-226).

## Rust design

Do not port the interface as a standalone trait. Fold it into the stage trait as one method, `fn stats(&self) -> StageStats`, because in the Rust design every pipeline stage is the only kind of stats producer on the media path (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]). `NodeStatsBlock`, a mutable Jackson tree with derived ratios, becomes a `#[derive(Serialize)] StageStats` snapshot struct built on demand from inline counters (R-mx-010: `/colibri/stats` and debug state read snapshots; nothing per packet). The `metrics` crate counters stay live; `StageStats` is the one-shot view for REST/debug rendering. Change from upstream that is safe: a struct return instead of a JSON tree — the JSON shape is reproduced at the serialization boundary, so consumers see the same keys.

## Performance opportunities

None applies. The interface is a cold-path declaration; it allocates only when debug state is requested, which is operator-driven, not per packet (docs/10-performance-playbook.md#5: no allocation, copy, lock, or syscall on any data path).

## Tests and fixtures

No upstream test targets this interface directly; coverage rides the debug-state tests of `NodeVisitorTest` and the stats assertions in the module harnesses. No fixtures needed. `decision: adapt` with empty `tests_to_port`: the interface disappears into the stage trait, and its behavior is asserted by the ported `NodeVisitorTest` semantics (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]).

## Open questions

none
