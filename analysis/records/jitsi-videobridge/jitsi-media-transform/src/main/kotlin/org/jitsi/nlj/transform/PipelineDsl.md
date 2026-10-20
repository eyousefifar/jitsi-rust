---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt
lang: kt
loc: 79
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: replace
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
---

## Purpose

The little DSL both pipelines use at construction time. `pipeline { node(...); demux(...) { packetPath { ... } } }` builds a linked node chain and returns its head. Conditions let callers include or skip nodes from config without duplicating the pipeline definition.

## In the system

`RtpReceiverImpl` builds its whole inbound tree with it, including the nested `demux("SRTP/SRTCP")` and `demux("Media Type")` blocks (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:209-261). `RtpSenderImpl` builds three pipelines with it: `outgoingRtpRoot`, `outgoingRtxRoot`, and `outgoingRtcpRoot` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:164-231). Both call it exactly once per pipeline, in field initializers; nothing mutates the tree after build.

## Behavior notes

1. `PipelineBuilder.addNode` appends: first node becomes `head`, every later node is attached to the current `tail`, and the tail pointer moves (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/PipelineDsl.kt:37-48).
2. Attaching after a `DemuxerNode` throws: demuxers only accept packet *paths*, not a chain successor (PipelineDsl.kt:41-45). `Node.attach` also throws on replacing an existing child without `detachNext` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:67-71). So a malformed pipeline is a construction-time crash, not a runtime packet error.
3. `node(node, condition)` adds the node only when `condition()` holds; both pipelines use it to gate `PacketLossNode` on debug config (PipelineDsl.kt:50-54; RtpReceiverImpl.kt:212; RtpSenderImpl.kt:187).
4. `simpleNode(name, handler)` wraps a `(PacketInfo) -> PacketInfo?` lambda in an anonymous `TransformerNode` whose `aggregationKey` is the given name (PipelineDsl.kt:61-69). `RtpSenderImpl` uses it for the RTCP sender-SSRC setter (RtpSenderImpl.kt:213-221).
5. `demux(name, block)` creates an `ExclusivePathDemuxer`, applies the block (which registers `ConditionalPacketPath`s), and appends it (PipelineDsl.kt:71-74). `packetPath` inside the block sets `name`, `predicate`, and `path` on a `ConditionalPacketPath` and adds it (PipelineDsl.kt:29-31).
6. `build()` returns the head node; an empty pipeline crashes on `head!!` (PipelineDsl.kt:76).
7. The receive tree attaches the same node object to multiple branches where sharing is wanted: `packetStreamStats` is used directly at the receive root (RtpReceiverImpl.kt:210), while the sender clones a sharing wrapper via `createNewNode()` for each branch (RtpSenderImpl.kt:185, 230; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt]]).

## Rust design

Replace with a typed builder that produces the static stage list of docs/07 section 4 (reason below). Sketch:

```rust
let recv: Pipeline = Pipeline::build(|b| {
    b.stage(packet_stream_stats);
    b.demux("SRTP/SRTCP", |d| {
        d.path("SRTP", kind_is_rtp, |b| { /* stage list */ });
        d.path("SRTCP", kind_is_rtcp, |b| { /* stage list */ });
    });
});
```

`Pipeline` holds `Vec<Stage>`; a demux stage holds `Vec<(Predicate, Vec<Stage>)>`. The `condition` parameter stays a `bool` evaluated at build time — identical semantics to fact 3, resolved once, no per-packet check. `simpleNode` becomes `b.transform(name, closure)` over the same `Stage` trait. `build()` returns `Result<Pipeline, EmptyPipeline>` instead of `!!` crash. The RTX re-entry (RtpSenderImpl.kt:178-185, where the RTX list ends by joining the main list at `absSendTime`) becomes an explicit enum: the endpoint task runs the RTX prefix list then continues at the shared suffix index; no cyclic object graph exists.

Reason `replace` is safe (docs/11 rule 3.3): the DSL is construction-time sugar; the runtime behavior it must reproduce is exactly "these stages, this order, these predicates", which the builder encodes. Malformed-shape errors (facts 2, 6) move to `Result`/`debug_assert!` at build time, which is stricter, not looser.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): construction runs once per pipeline, so the DSL itself is off every hot path. What it *builds* is the hot path: the linked-object chain it produces costs one virtual dispatch and one `next()` hop per stage per packet (Node.kt:106-120). The static `Vec<Stage>` removes the hop and keeps dispatch monomorphic per stage.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build a fixed stage list (and fixed demux branch lists) instead of a heap-linked node chain | Removes per-stage `nextNode` null checks and polymorphic hops; enables in-order iteration with no pointer chasing | low | Stage set is fixed at construction (facts 1-5); indirection buys nothing per packet (docs/10#5 item 1, docs/07#4) |

## Tests and fixtures

No upstream test exercises the DSL itself; its output is validated by every module harness that drives a pipeline (`RtpReceiverHarness`, `EndToEndHarness`, listed in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]). Port those harnesses; they are the acceptance gate for stage order. `decision: replace` with empty `tests_to_port` is the written reason: no DSL-specific test exists upstream.

## Open questions

none
