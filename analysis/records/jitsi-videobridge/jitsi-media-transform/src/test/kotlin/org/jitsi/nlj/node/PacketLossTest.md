---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt
lang: kt
loc: 54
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketLossNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/Utils.kt]]"
---

## Purpose

Kotest spec pinning `PacketLossNode` burst-loss determinism under config `uniform-rate=0, burst-size=3, burst-interval=100`.

## In the system

Listed in the `tests_to_port` of `PacketLossNode` and `Node`. Uses the `processPackets` helper from `node/Utils.kt`.

## Behavior notes

1. With uniform rate 0 the config parses to `uniformRate=0, burstSize=3, burstInterval=100` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt:30-40).
2. The first burst starts at packet 100: 99 packets pass, then exactly 3 in a row are dropped, then 97 pass, then 3 more drop (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt:44-48).
3. The input is one cloned Opus sample RTP packet reused for every iteration (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt:54).

## Rust design

Port in `crates/bridge::nlj::pipeline::packet_loss::tests` as `#[test] fn burst_loss_drops_exactly_burst_size_every_interval()`. Feed 202 sequential packets through the ported node with a seeded RNG; assert the pass/drop ladder 99/3/97/3 exactly. Safe: test-only.

## Performance opportunities

none applies — a test file.

## Tests and fixtures

Port target: `crates/bridge::nlj::pipeline::packet_loss::tests::burst_loss`. The `audioPacketBytes` sample from `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt` is the input vector worth extracting. Config keys `prefix.uniform-rate/burst-size/burst-interval` must load identically.

## Open questions

none
