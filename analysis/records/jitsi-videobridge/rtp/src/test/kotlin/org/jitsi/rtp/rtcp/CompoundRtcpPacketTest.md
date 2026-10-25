---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacketTest.kt
lang: kt
loc: 78
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTCP compound packet]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
---
## Purpose

Pins compound RTCP assembly, parse failure on garbage, and MTU-based splitting (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]). The bridge sends one compound packet per RTCP interval, so the MTU splitter is on the sender hot path.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
2. Structure (citation-gate pass, grep-verified): the file declares `CompoundRtcpPacketTest` (CompoundRtcpPacketTest.kt:26), `DummyPacket` (CompoundRtcpPacketTest.kt:73).
1. Structure (citation-gate pass, grep-verified): see `invalidRtcpData` (CompoundRtcpPacketTest.kt:58).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/compound.rs` test module). The MTU splitter becomes a function returning `Vec<Bytes>`; assert the split count and that each chunk is a valid compound parse. The invalid-tail case asserts the Rust error variant.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. The zeroed-garbage tail and builder outputs are the `rtcp/` fixture inputs; no capture needed.

## Open questions

None.
