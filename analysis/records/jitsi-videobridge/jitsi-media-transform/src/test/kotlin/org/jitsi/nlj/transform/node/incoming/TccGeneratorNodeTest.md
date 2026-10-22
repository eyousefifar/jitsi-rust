---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt
lang: kt
loc: 346
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTCP, transport-cc]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
---

## Purpose

Acceptance test for `TccGeneratorNode`: transport-cc feedback timing, report contents under loss and reordering, sequence-number wraparound, and the loss-listener accounting.

## In the system

Tests `TccGeneratorNode` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]). Packets carry a transport-cc header extension (`extensionId 5`); signaling comes from `Vp8PayloadType(100, …, setOf("transport-cc"))`. The `LossListener` doubles as the loss-statistics assertion hook.

## Behavior notes

1. With TCC not signaled, no feedback is produced; with TCC signaled, 11 packets at 10 ms spacing produce exactly one TCC packet after the 100 ms media-send interval, containing 11 reports (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt:73-117).
2. A marked packet forces a TCC packet immediately: a mark at packet 3 yields 2 TCC packets total (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt:118-159).
3. Loss accounting: 7 packets spread across the sequence space (0, 10000, ..., 60000) report 7 received and 6*9999 lost; TCC packets stay under 1500 bytes; cycling 100k sequence numbers yields exactly 9999 TCC packets (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt:160-237).
4. After a loss, the next TCC packet's first report is `UnreceivedPacketReport(11)`; after a reorder, the base becomes the reordered packet (`ReceivedPacketReport(9)`) and loss stats go back to 0 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt:238-326).

## Rust design

Port as `crates/bridge::pipeline::tcc_generator_node::tests`. Keep the `Random(1234)` fuzz context and the cycle/loss cycle counts (100000 -> 9999 packets) as Rust loops with a seeded PRNG. Assert report types via the Rust TCC report enum.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::tcc_generator_node::tests`. Vectors: the 0/10ms send cadence, the gap series `(0,10000,...,60000)`, and the reorder script `10 then 9(t-10ms) then 20`. Risk medium: the wraparound and fuzz contexts must be ported in full. No fixtures.

## Open questions

none
