---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt
lang: kt
loc: 88
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port  # this file IS the test
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, SRTP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/pcaps/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/AbstractPacketProducer.kt]]"
---

## Purpose

Pins the receiver's zero-copy contract: the same backing byte array that enters the receive pipeline must leave it, so pooled arrays can be returned safely. Upstream is a `main()`, not a CI test yet.

## In the system

Listed in the `tests_to_port` of `RtpReceiverImpl`. Uses `ReceiverFactory` and `PcapPacketProducer`.

## Behavior notes

1. The producer records each input array's `System.identityHashCode`; the receiver's output handler verifies every outgoing array id was seen on input (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt:61-70,74-79).
2. Only the backing array matters, not the `ByteBuffer` wrapper — the file's own note (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt:29-35).
3. Upstream marks itself "TODO: turn this into a real test"; a nonzero new-array count is only printed, never asserted (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/RtpReceiverNoNewBufferTest.kt:36,87).

## Rust design

Port in `crates/bridge::nlj::receiver::tests`. The Rust `Bytes`-handle pipeline makes the property structural: assert the outgoing `Bytes` points into the same allocation as the input (compare `as_ptr` range and refcount). This promotes the printed counter to a real assertion. Safe: pins upstream intent, no wire impact.

## Performance opportunities

none applies — a test file.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

Port target: `crates/bridge::nlj::receiver::tests::no_new_buffer`. Fixture: the shared PCAP packet set; SRTP keys from Pcaps.kt.

## Open questions

none
