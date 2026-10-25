---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacketTest.kt
lang: kt
loc: 170
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [RTCP congestion control feedback (CCFB)]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacket.kt]]"
---
## Purpose

Pins the CCFB (RFC 8888 congestion control feedback) builder's wire layout through length arithmetic rather than golden bytes (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacket.kt]]). CCFB is the modern replacement for transport-cc feedback toward senders.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacketTest.kt:16. The Rust port pass replays them.
2. Structure (citation-gate pass, grep-verified): the file declares `RtcpFbCcfbPacketTest` (RtcpFbCcfbPacketTest.kt:15), `PacketInfoMatcher` (RtcpFbCcfbPacketTest.kt:124).

## Rust design

Port as unit tests in `crates/bridge` (`crates/bridge/src/rtcp/ccfb.rs` test module) over a builder producing `Bytes`. Model `PacketInfo` as an enum (Received/Unreceived) with ECN field; the arrival-offset quantization test needs a fixed-point compact-NTP conversion.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test being ported. Note upstream has no golden byte vector for CCFB; consider capturing one real Chrome/bridge CCFB for `rtcp/` later.

## Open questions

No golden-bytes coverage upstream — the Rust port would benefit from one captured wire sample to cross-check the length math.
