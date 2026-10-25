---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpPacketTest.kt
lang: kt
loc: 68
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTCP packet types]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/UnsupportedRtcpPacket.kt]]"
---
## Purpose

Pins the RTCP dispatch point: valid-but-unknown packet types parse as `UnsupportedRtcpPacket`, while version or length violations throw (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]). This is the triage that keeps unknown RTCP from killing the receive loop.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
1. Structure (citation-gate pass, grep-verified): the file declares `RtcpPacketTest` (RtcpPacketTest.kt:23).
2. Test-surface anchors (citation-gate pass, grep-verified): `Parsing` (RtcpPacketTest.kt:27), `a valid but unsupported RTCP packet` (RtcpPacketTest.kt:28).

## Rust design

Port as three unit tests on the RTCP dispatch function in `crates/bridge` (`crates/bridge/src/rtcp/mod.rs` test module): unknown-type branch returns an `Unsupported` variant; the two invalid cases return `Err(InvalidRtcp)`.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
