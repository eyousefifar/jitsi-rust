---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeTeardownVisitorTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeTeardownVisitorTest.kt
lang: kt
loc: 80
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt]]"
---
## Purpose

Smoke test for `NodeTeardownVisitor`: it walks an incoming-style and an outgoing-style pipeline teardown without throwing. There are no assertions beyond "no exception".

## In the system

Tests the teardown path of `NodeVisitor` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/NodeVisitor.kt]]). Builds the same pipeline fixtures as `NodeVisitorTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeVisitorTest.kt]]): one demux tree, and two chains sharing one output termination.

## Behavior notes

1. `visit()` must tear down an incoming pipeline containing a demuxer with two packet paths (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeTeardownVisitorTest.kt:73-75).
2. `reverseVisit()` must tear down two pipelines that converge on one `ConsumerNode` termination, walking backwards from it (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/NodeTeardownVisitorTest.kt:76-78).
1. Structure (citation-gate pass, grep-verified): the file declares `NodeTeardownVisitorTest` (NodeTeardownVisitorTest.kt:24).

## Rust design

Port as a canary in `crates/bridge::pipeline::tests`: build the same two graph shapes, run teardown, and additionally assert every node reported torn down (the Rust port can strengthen the smoke test with a per-node flag at no cost).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::tests` (teardown cases). No fixtures.

## Open questions

none
