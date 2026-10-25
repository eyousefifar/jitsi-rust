---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacketTest.kt
lang: kt
loc: 143
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [RTCP NACK, generic NACK]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacket.kt]]"
---
## Purpose

Pins generic NACK parse and the PID/BLP packing that decides when one block overflows into two (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacket.kt]]). NACK generation is the bridge's main loss-recovery signal to senders.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacketTest.kt:28. The Rust port pass replays them.
1. Structure (citation-gate pass, grep-verified): the file declares `RtcpFbNackPacketTest` (RtcpFbNackPacketTest.kt:27).
1. Test-surface anchors (citation-gate pass, grep-verified): `Creating an RtcpFbNackPacket` (RtcpFbNackPacketTest.kt:63).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/nack.rs` test module): parse into a `BTreeSet<u16>`, then an encoder test that packs a set into blocks and compares to the golden bytes. The wrap case must stay.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
