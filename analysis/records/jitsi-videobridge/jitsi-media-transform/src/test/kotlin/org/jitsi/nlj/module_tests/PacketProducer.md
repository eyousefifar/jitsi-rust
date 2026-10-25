---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/PacketProducer.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/PacketProducer.kt
lang: kt
loc: 24
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt]]"
---
## Purpose

Test-harness interface for anything that feeds packets into a receiver or sender under test. It defines the `PacketReceiver` typealias and the single `subscribe` method.

## In the system

Implemented only by `AbstractPacketProducer` in this package; no main-source type implements it (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt:25-43).

## Behavior notes

1. `PacketReceiver` is a plain function type `(Packet) -> Unit`; subscription is registration only, no queueing (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/PacketProducer.kt:20-24).
1. Structure (citation-gate pass, grep-verified): the file declares `PacketProducer` (PacketProducer.kt:21).

## Rust design

Port as a harness-only trait in the bridge integration-test support module: `type PacketReceiver<'a> = Box<dyn FnMut(&[u8]) + 'a>` and `trait PacketProducer { fn subscribe(&mut self, h: PacketReceiver); }`. Safe: test-only code, no wire impact.

## Performance opportunities

none applies — a 24-line test interface, not on any data path.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact. Port target: `crates/bridge::nlj::test_support` alongside the `PcapPacketProducer` port. No fixtures.

## Open questions

none
