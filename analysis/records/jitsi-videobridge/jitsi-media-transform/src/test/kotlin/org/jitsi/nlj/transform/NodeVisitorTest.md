---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt
lang: kt
loc: 115
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: []
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeTeardownVisitorTest.kt]]"
---

## Purpose

Acceptance test for `NodeVisitor` traversal order over both pipeline shapes the bridge uses: a demux tree (incoming) and converging chains (outgoing).

## In the system

Tests `NodeVisitor.visit`/`reverseVisit` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]) with a `TestVisitor` that records node names.

## Behavior notes

1. Forward `visit` over the incoming pipeline reaches exactly 6 nodes in pipeline order, demux paths in declaration order: Node 1, Node 2 demuxer, then path 1's two nodes, then path 2's two nodes (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt:83-97).
2. The demuxer node's visited name is `"Node 2 demuxer"` — the DSL appends the suffix, which callers may rely on for stats keys (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt:91).
3. `reverseVisit` from a shared termination reaches 7 nodes: pipeline 1's three nodes, then pipeline 2's three, then the termination last (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt:98-113).

## Rust design

Port as `crates/bridge::pipeline::tests` (visitor module). In Rust the graph is an arena of node ids; assert traversal order as a `Vec<&str>` of names. Keep the name-suffix fact for stats-key parity.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::tests`. Vectors: the two expected orderings (6-node and 7-node name lists). No fixtures.

## Open questions

none
