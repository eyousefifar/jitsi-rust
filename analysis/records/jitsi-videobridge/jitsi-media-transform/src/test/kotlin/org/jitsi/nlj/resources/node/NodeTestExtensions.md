---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/node/NodeTestExtensions.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/node/NodeTestExtensions.kt
lang: kt
loc: 31
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt]]"
---
## Purpose

One test extension: `Node.onOutput(func)` attaches a verifier `ConsumerNode` that runs `func` on every output, letting specs assert inside the pipeline.

## In the system

Imported by `CompoundRtcpParserTest` and `KeyframeRequesterTest`.

## Behavior notes

1. The verifier passes each `PacketInfo` to the caller's closure (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/node/NodeTestExtensions.kt:23-27).
2. Its `trace` invokes the tracing lambda instead of swallowing it, unlike `CollectorNode`'s empty trace (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/node/NodeTestExtensions.kt:29).
1. Structure (citation-gate pass, grep-verified): the file declares `Node` (NodeTestExtensions.kt:22).

## Rust design

Port as `test_support::on_output(node, f)` where `f: Arc<dyn Fn(Packet)>` runs on each output — the Rust pipeline's sink is already a closure, so this shrinks to passing the assertion closure in. Safe: test-only.

## Performance opportunities

none applies — a test helper.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::pipeline::test_support::on_output`. Used by the CompoundRtcpParser and KeyframeRequester port tests.

## Open questions

none
