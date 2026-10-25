---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacketTest.kt
lang: kt
loc: 211
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [RTCP transport-cc feedback]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/LastChunk.kt]]"
---
## Purpose

Pins transport-cc feedback parse (RLE chunks, status-vector chunks, negative deltas) and the builder round trip with missing packets (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]). This is the feedback the bridge consumes for the delay-based estimator (R-mx-003).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacketTest.kt:31. The Rust port pass replays them.
2. Structure (citation-gate pass, grep-verified): the file declares `RtcpFbTccPacketTest` (RtcpFbTccPacketTest.kt:30), `Int` (RtcpFbTccPacketTest.kt:32).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/tcc.rs` test module): parse each vector into an iterator of packet reports; assert seq->deltaTicks maps. The builder test needs the `LastChunk` machinery — port with the LastChunk record's acceptance.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. The three vectors are the `rtcp/` transport-cc slice; the `Create an RtcpFbTccPacket` context at :174-184 is a stub (asserts only builder return values) — port it as a smoke test only.

## Open questions

None.
