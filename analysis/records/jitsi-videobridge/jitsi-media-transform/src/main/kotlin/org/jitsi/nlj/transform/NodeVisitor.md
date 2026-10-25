---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt
lang: kt
loc: 112
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: replace
risk: low
requirements: [R-mx-006, R-mx-010]
touchpoints: [RTP, RTCP]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeTeardownVisitorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/DebugStateMode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt]]"
---
## Purpose

Defines the tree-walk machinery used for everything except packet forwarding: stats collection, debug-state rendering, event fan-out, node enumeration, and teardown. The base class offers a forward `visit` (single root, many leaves) and a `reverseVisit` (many inputs, single termination), each delegating to an abstract `doWork` per node.

## In the system

Both pipelines drive it. `RtpReceiverImpl` calls `NodeDebugStateVisitor.visit`, `NodeEventVisitor.visit`, and `NodeTeardownVisitor.visit` from its root (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:290, 309, 350). `RtpSenderImpl` calls the same three via `reverseVisit` from its single termination node, because the send side is a set of input paths converging on one output (RtpSenderImpl.kt:345, 360, 369). The walk reaches demuxer branches because `DemuxerNode.visit` recurses into every conditional path (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:533-540).

## Behavior notes

1. `visit(node)` calls `doWork(node)` then recurses into `node.getChildren()` depth-first (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt:27-30).
2. `reverseVisit(node)` recurses into `node.getParents()` first, then calls `doWork(node)` — a postorder walk that still *reports* nodes in forward order, which the comment says is deliberate so stats read normally (NodeVisitor.kt:43-51).
3. Both walks carry an upstream TODO: no protection against visiting a node twice under cycles (NodeVisitor.kt:40-41). Cycles exist in practice: `RtpSenderImpl`'s RTX pipeline re-enters the main pipeline at `absSendTime`, and `packetStreamStats.createNewNode()` shares one stats object across branches (RtpSenderImpl.kt:178-185, 196, 230). `unverified`: whether any production walk actually revisits a node.
4. `NodeStatsVisitor` sums `node.getNodeStats()` blocks into one aggregate block (NodeVisitor.kt:55-60).
5. `NodeDebugStateVisitor` writes each node's JSON under its `name` key; `DebugStateMode.FULL` uses full node stats, other modes use the cheaper `statsJson()` (NodeVisitor.kt:62-72).
6. `NodeEventVisitor` delivers one `Event` to every node's `handleEvent` (NodeVisitor.kt:74-78).
7. `NodeSetVisitor` collects the node set (NodeVisitor.kt:83-87). `unverified`: no main-tree caller found by grep; it appears test/debug-only.
8. `NodeTeardownVisitor.doWork` stops the node, then removes it: demuxers lose their packet paths, other nodes call `detachNext` (NodeVisitor.kt:89-96). It overrides `visit` to do children first (NodeVisitor.kt:98-101) and overrides `reverseVisit` to copy the parent list before iterating, because `doWork` mutates that list (NodeVisitor.kt:103-111).

## Rust design

Replace the visitor machinery with direct iteration over the static stage list (this file has no data path, so replacement is safe — see reason below). The Rust pipeline is a flat, build-time-fixed `Vec<Stage>` with demux stages owning their branch lists (docs/07-rust-port-architecture.md#4; [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]). Therefore:

- `NodeEventVisitor` becomes `for stage in &mut stages { stage.handle_event(&ev) }`, where a demux stage forwards into its branches. The send pipeline's reverse traversal disappears: the port keeps one stage list per pipeline, so event order is list order. This is the safe replacement for facts 1-2.
- `NodeDebugStateVisitor`/`NodeStatsVisitor` become one method that folds `stage.stats()` into a `serde_json::Map` keyed by stage name (R-mx-010). `DebugStateMode` maps to the same FULL/basic switch.
- `NodeTeardownVisitor` disappears: teardown is dropping the pipeline task, which drops the stages and returns all pooled buffers via `Drop` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]). The "stop flushes caches" behavior moves to each stage's explicit `stop()` called once before drop, so per-SSRC caches (RED, outgoing packet cache) still release buffers deterministically.
- The shared-stats-node duplication problem (fact 3) cannot occur: stats counters live in one place because there is one list entry.

Reason `replace` is safe (docs/11 rule 3.3): visitors are control plumbing, not observable protocol behavior. The only externally visible outputs are the stats/debug JSON key layout and which stages receive events; both are preserved by keeping stage names and order identical to the upstream tree walk.

## Performance opportunities

None applies. All walks here run on operator or lifecycle triggers, never per packet (docs/10-performance-playbook.md#5 item 1-4: no per-packet allocation, copy, lock, or syscall). The one perf-relevant fact is negative: upstream's per-packet path pays nothing for this file.

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt` (order-sensitive walk assertions) and `NodeTeardownVisitorTest.kt` as tests over the Rust stage list: assert event delivery order, stats aggregation order, and that teardown stops every stage exactly once. No wire fixtures needed.

## Open questions

1. Exact JSON key layout upstream emits for debug state (`NodeStatsBlock` key names) must be captured when `NodeStatsBlock` gets its record, so `/debug` output stays diff-comparable. Resolve by extracting a debug-state fixture from a running bridge. resolved: NodeStatsBlock's record pins the key names (corpus complete); the /debug JSON stays diff-compatible by using those names
