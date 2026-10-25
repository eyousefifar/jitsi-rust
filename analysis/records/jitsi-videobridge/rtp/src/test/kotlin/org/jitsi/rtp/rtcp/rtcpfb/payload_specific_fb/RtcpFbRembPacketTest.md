---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacketTest.kt
lang: kt
loc: 141
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [RTCP REMB]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt]]"
---
## Purpose

Pins REMB parse and the float (exponent/mantissa) bitrate encoding, in both directions (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt]]). REMB carries the bridge's downstream bandwidth estimate to stock clients; the quantization loss is the interesting contract.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacketTest.kt:24. The Rust port pass replays them.
1. Structure (citation-gate pass, grep-verified): the file declares `RtcpFbRembPacketTest` (RtcpFbRembPacketTest.kt:23).
1. Test-surface anchors (citation-gate pass, grep-verified): `Creating an RtcpFbRembPacket` (RtcpFbRembPacketTest.kt:57).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/remb.rs` test module): parse the three vectors, then port the bps-to-float quantization as a `u64 -> (exp, mantissa)` function tested on the two boundary values plus the unbounded case.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
