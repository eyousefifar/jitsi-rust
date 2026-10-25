---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt
lang: kt
loc: 576
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: replace
risk: high
requirements: [R-mx-006, R-mx-010]
touchpoints: [RTP, RTCP, SRTP, transport-cc]
rust_crates: [bytes, tracing, metrics]
perf_items: 4
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/ExclusivePathDemuxerTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeStatsProducer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketCacher.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketLossNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/PaddingTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
---
## Purpose

The whole pipeline engine. `Node` links stages into a chain and forwards packets with `next()`; `StatsKeepingNode` wraps every stage with counters and timing; the leaf classes (`TransformerNode`, `NeverDiscardNode`, `ModifierNode`, `FilterNode`, `ObserverNode`, `ConsumerNode`, `MultipleOutputTransformerNode`, `DemuxerNode`, `ExclusivePathDemuxer`) fix each stage's forwarding contract. Every other file in `transform/node/` is a subclass of something in this file.

## In the system

Both pipelines are built from these types via the DSL (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt]]): the receive tree in `RtpReceiverImpl` and the three send pipelines in `RtpSenderImpl` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:209-273; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:164-231). `Node` implements `PacketHandler`, so the chain's exit hands packets to any other `PacketHandler`, for example the endpoint's outgoing handler through a terminal `ConsumerNode` (RtpSenderImpl.kt:151-160). Control operations (events, debug state, teardown) walk the same objects through visitors (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]). docs/07-rust-port-architecture.md#4 items 2-3 place this machinery on the per-endpoint task as a static stage list (R-mx-006); [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]] already commit to that design — this record defines it.

## Behavior notes

Chain mechanics (`Node`, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:46-165):

1. A node holds one `nextNode` and a lazy list of `inputNodes` (parents); `attach` sets the child and registers this node as its parent, and throws if a child already exists — replacement requires `detachNext` first (Node.kt:50-51, 67-81).
2. `next(packetInfo)` runs every registered plugin observer, then calls `nextNode?.processPacket`. If no child is attached, the packet is silently dropped and its buffer is NOT returned to the pool (Node.kt:106-111). A list overload loops the same body (Node.kt:113-120).
3. `next` is `protected`: subclasses decide if and when to forward; the base class never forwards on its own (Node.kt:106).
4. `handleEvent` and `stop` default to no-op (Node.kt:98-104). `visit(visitor)` defaults to visit-self-then-children; `DemuxerNode` overrides it to recurse into every packet path (Node.kt:59-61, 533-540).
5. Debug globals: `TRACE_ENABLED` and `PLUGINS_ENABLED` are companion `var`s; enabling payload verification installs the `PayloadVerificationPlugin` globally and turns on `PacketInfo` payload verification (Node.kt:135-165; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt]]).
6. `trace(f)` is abstract so a derived frame appears on the stack during profiling; with tracing off it is not called (Node.kt:124-133, 209-216).

Stats (`StatsKeepingNode`, Node.kt:175-321):

7. `processPacket` is the public entry: it calls `onEntry`, then `doProcessPacket` (wrapped in `trace` only when tracing is on) (Node.kt:209-216). Subclasses implement `doProcessPacket`.
8. `onEntry` (when `enableStatistics`) reads one `System.nanoTime()`, counts the packet and its bytes, appends a timeline event, and stamps first/last packet times (Node.kt:234-247). Entry/exit strings are preallocated per node to avoid per-packet string allocation (Node.kt:53-55).
9. `doneProcessing` must be called by the subclass after its own work and before forwarding; it accumulates total and max processing duration and counts outputs. A null/list overload handles drops and fan-out (Node.kt:249-281).
10. `packetDiscarded` counts the discard and returns the buffer to the pool (Node.kt:283-286).
11. `stop` runs once per node: it merges the node's counters into `globalStats`, a `ConcurrentHashMap` keyed by `aggregationKey` (the class simple name, or a custom name), under `synchronized(globalStats)` (Node.kt:288-300, 232). `getStatsJson` renders that map plus the payload-verification failure count (Node.kt:302-321).

Leaf contracts (Node.kt:367-576):

12. `NeverDiscardNode` always forwards the original instance after `handlePacket`; `ModifierNode` and `ObserverNode` are its in-place and read-only specializations (Node.kt:372-427, 453-460).
13. `TransformerNode.transform` returns a packet or null; null means drop via `packetDiscarded`, and calling `packetDiscarded` directly is forbidden by a thrown exception (Node.kt:387-402). `PluggableTransformerNode` takes the transform function dynamically (Node.kt:405-415).
14. `FilterNode` drops when `accept` returns false; `PredicateFilterNode` wraps a predicate (Node.kt:432-448).
15. `ConsumerNode` never forwards and forbids children; its terminal use is the send pipeline's termination node, which forwards to the outgoing handler or discards (Node.kt:465-478; RtpSenderImpl.kt:151-160).
16. `MultipleOutputTransformerNode` forwards a list — the one-to-many contract `AudioRedHandler` relies on (Node.kt:483-492; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]).
17. `DemuxerNode` holds a `CopyOnWriteArraySet` of `ConditionalPacketPath { name, predicate, path, packetsAccepted }`; `addPacketPath` also links the path root's parents to the demuxer so reverse traversal works; `attach`/`detachNext` throw (Node.kt:494-531). Stats include `packets_accepted_<path>` per path (Node.kt:542-556).
18. `ExclusivePathDemuxer` tests paths in registration order and gives the packet to the FIRST path whose predicate matches — exact first-match-wins propagation; with no match the packet is discarded (buffer returned) (Node.kt:561-576).

## Rust design

Replace the object chain with a static stage list plus an explicit flow enum, per docs/07-rust-port-architecture.md#4 and the committed designs in RtpReceiverImpl.kt.md and PacketInfo.kt.md. This file defines the core types the whole `bridge::pipeline` crate builds on:

```rust
enum Flow {
    Next(PacketInfo),          // facts 12-14 path
    FanOut(SmallVec<[PacketInfo; 2]>),  // fact 16 path
    Consumed,                  // fact 15: terminal stage handled it
    Dropped,                   // transform returned null / no demux path
}

trait Stage {
    fn process(&mut self, pkt: PacketInfo) -> Flow;
    fn handle_event(&mut self, _ev: &Event) {}        // fact 4 default no-op
    fn stop(&mut self) {}                              // fact 4 default no-op
    fn stats(&self) -> StageStats { StageStats::default() }  // see NodeStatsProducer record
}
```

- The executor runs `for stage in stages { match stage.process(pkt) { ... } }` on the endpoint task; `FanOut` drains each item through the remaining stages (upstream feeds a list straight into `next`, fact 16 and Node.kt:113-120 — same semantics). The demux stage owns `Vec<(KindPredicate, Vec<Stage>)>` and implements fact 18 with a `match` on `PacketInfo.kind`; first arm wins, `_` arm is `Flow::Dropped`.
- Leaf classes become adapter constructors, not types: `observer_stage(name, f)`, `modifier_stage(name, f)`, `transform_stage(name, f)` returning `Flow`, `filter_stage(name, pred)`, `consumer_stage(name, f)`. Every concrete stage record (PacketCacher, PacketParser, PacketStreamStatsNode, AudioRedHandler, PacketLossNode) builds on these.
- Facts 1-3 (attach/detach/parents/silent-drop) disappear by construction: the list is built once by the builder (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt]] record); a terminal stage must exist, so the upstream silent-drop-without-buffer-return bug class (fact 2) cannot occur — `Flow::Dropped` and `Drop for PacketInfo` always return the buffer.
- Stats (facts 7-11): counters live inline in each stage; the `nanoTime` read per packet becomes one `Instant` captured once per drain batch and passed by reference, replacing upstream's per-stage per-packet clock read (fact 8). The timeline events (fact 8) exist only under a debug feature and then map to `tracing` spans. `globalStats` aggregation-on-stop moves to the stats actor, keyed by stage name (`aggregationKey` semantics preserved, fact 11).
- Debug globals (facts 5-6) become compile-time/runtime feature flags; the plugin set becomes one optional observer hook in the executor loop, inactive in production.

Reason `replace` is safe (docs/11 rule 3.3): the class hierarchy is dispatch plumbing. The observable contracts to preserve are: stage order per pipeline, first-match demux (fact 18), drop-vs-forward per stage contract, buffer return on every drop, event delivery to every stage, and stats key names. All are preserved or made stricter (see fact 2 fix). Wire behavior changes zero.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates per packet per stage: a timeline event when enabled, plus `next()`'s plugin-set iteration; static dispatch plus feature-gated timeline drives steady-state allocation to zero. (2) No data copies happen in this file; copies come from re-typing in subclasses (PacketInfo record). (3) Locks: `globalStats` only on stop (cold); none per packet here. (4) No syscalls. (5) At 10x scale (100k pps x ~12 stages): the first walls are the per-stage virtual dispatch and the per-stage `System.nanoTime` calls (2 clock reads per stage per packet when stats on). (6) S1, S3, S4 apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Static stage list, return-value flow instead of `next()` virtual hops | Removes ~1 virtual call + 1 null check per stage per packet (~12 per packet) | medium: fan-out and demux semantics must match facts 16-18 exactly | docs/10#2 S3/S4: stage set is fixed at build; dynamic linking buys nothing per packet |
| One timestamp per drained batch instead of `System.nanoTime` per stage entry | Removes ~24 clock reads per packet (fact 8) | low | docs/10#5 item 1: one `Instant` per batch is statistically equivalent for ms-scale stats |
| Counters as inline `u64`s, aggregation only on stop/tick | Removes per-packet stats-object work and the timeline event allocation | low | docs/10#2 S1: counters are fixed shape; upstream already preallocated strings to dodge this cost (fact 8) |
| Demux by `match` on parsed kind instead of predicate set scan + instanceof | Removes per-packet predicate iteration on both demux points | low | docs/10#5 item 2: classify once at parse, then match on the variant |

## Tests and fixtures

Port `NodeVisitorTest.kt` semantics for event/stats/teardown walk order (see the NodeVisitor record) and `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt`, which drives packets through filter/drop paths of this engine. Add Rust-only unit tests for `Flow` semantics: filter drop returns the buffer, fan-out delivers every item downstream in order, demux is first-match-wins, consumer terminates. The `RtpReceiverNoNewBufferTest` gate (see RtpReceiverImpl record) is the acceptance test that the executor allocates nothing per packet. Fixtures: shared `rtp/` streams.

## Open questions

1. `StatsKeepingNode.doneProcessing` timing measures only the stage's own work before forwarding (fact 9). Whether any consumer of `average_time_per_packet_ns` compares these numbers across stages in monitoring dashboards. resolved: no upstream consumer reads it — the key appears only where it is computed (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:352; grep of jvb/src/main and jitsi-media-transform/src/main finds no other occurrence), so it surfaces only via the transceiver debug state and no dashboard comparison exists upstream; the `StageStats` key names can be frozen for `/debug` parity.
2. The `PluggableTransformerNode` dynamic-transform pattern (fact 13) has two uses in RtpSenderImpl; whether the Rust builder should expose an equivalent dynamic stage or inline both uses at build time. resolved: inlining suffices — both uses install the same build-time `preProcesor` closure (`RTP pre-processor` and `RTCP pre-processor`, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:172, 202), so the Rust sender builder can wire both stages to the sender's preprocessor at construction with no dynamic stage; see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.md (corpus complete).
