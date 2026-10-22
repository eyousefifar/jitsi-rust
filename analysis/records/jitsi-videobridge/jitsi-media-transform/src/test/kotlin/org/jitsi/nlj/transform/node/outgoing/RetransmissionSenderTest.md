---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt
lang: kt
loc: 99
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP, RTX]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
---

## Purpose

Acceptance test for `RetransmissionSender`: a retransmitted packet on a stream with an RTX association is rewritten to the RTX SSRC and payload type; without one it passes through untouched.

## In the system

Tests `RetransmissionSender.processPacket` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]). Setup registers `RtxPayloadType(96, apt=100)` and a `RemoteSsrcAssociation(1234 -> 5678, RTX)` in the store.

## Behavior notes

1. A packet whose SSRC (1234) has an RTX association leaves with ssrc 5678 and payloadType 96 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt:72-82).
2. A packet on an unassociated stream (ssrc 9876, PT 99) is forwarded unchanged (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt:84-96).
3. The test avoids mocking packets because mock frameworks fail on the byte-array base class; it builds plain 1500-byte RTP shells instead (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt:42-55).

## Rust design

Port as `crates/bridge::pipeline::retransmission_sender::tests`. Rust ownership removes the mock problem entirely; build two owned packets and assert the rewritten SSRC/PT fields.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::pipeline::retransmission_sender::tests`. Vectors: the association tuple `(origSsrc=1234, rtxSsrc=5678, pt 100 -> 96)`. Note: this upstream test covers SSRC/PT rewrite only; OSN handling has no upstream unit test (covered via `rtp/rtx-packet.bin` per the source record). No new fixtures.

## Open questions

none
