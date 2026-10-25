---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpByePacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpByePacketTest.kt
lang: kt
loc: 98
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTCP BYE]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
---
## Purpose

Pins RTCP BYE parse and serialize with and without the optional reason string (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt]]). The bridge sends BYE on endpoint expiry; the reason field rides the wire to stock clients.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `RtcpByePacketTest` (RtcpByePacketTest.kt:28).
2. Structure (citation-gate pass, grep-verified): see `rtcpByeNoReason` (RtcpByePacketTest.kt:31), `byeReason` (RtcpByePacketTest.kt:38).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/bye.rs` test module): parse from `&[u8]`, write to `BytesMut`, assert equality. The commented-out serialize-to-existing-buffer case is covered by the Rust write-into-slice API naturally.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
