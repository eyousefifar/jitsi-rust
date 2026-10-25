---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/Utils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/Utils.kt
lang: kt
loc: 38
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt]]"
---
## Purpose

Test doubles for pipeline nodes: a `CollectorNode` that records outputs, and a `processPackets` helper that drives a node over a list and returns what came out.

## In the system

Used by `PacketLossTest` here; the same package pattern (`onOutput` in `resources/node/NodeTestExtensions.kt`) backs the RTCP tests.

## Behavior notes

1. `CollectorNode` accumulates every received packet cast to `RtpPacket` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/Utils.kt:23-30).
2. `processPackets` attaches the collector as the node's next, pushes each packet, then detaches — so the helper is reusable per call (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/Utils.kt:32-38).
1. Structure (citation-gate pass, grep-verified): the file declares `CollectorNode` (Utils.kt:22).

## Rust design

Port in `crates/bridge::nlj::pipeline::test_support`: `struct Collector(Arc<Mutex<Vec<Packet>>>)` plus `fn process_packets(node, pkts) -> Vec<Packet>`. Attach/detach maps to wiring the sink then unwinding. Safe: test-only.

## Performance opportunities

none applies — a test helper.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::pipeline::test_support`. Consumed by the PacketLossNode port test.

## Open questions

none
