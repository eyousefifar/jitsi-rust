---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/TransportLayerRtcpFbPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/TransportLayerRtcpFbPacket.kt
lang: kt
loc: 30
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTCP-FB, transport-cc, NACK, CCFB]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/tcc/RtcpFbTccPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/ccfb/RtcpFbCcfbPacket.kt]]"
---

## Purpose

Abstract marker for RTCP transport-layer feedback packets: packet type 205 (RFC 4585 section 6.2). It groups NACK (FMT 1), transport-cc (FMT 15), and congestion-control feedback (FMT 11) under one PT (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/TransportLayerRtcpFbPacket.kt:21-30).

## In the system

`RtcpFbPacket.parse` uses `TransportLayerRtcpFbPacket.PT` (205) as the first dispatch arm (RtcpFbPacket.kt:61, 76-83). Builders of the three concrete packets stamp `packetType = PT` (RtcpFbNackPacket.kt:94, RtcpFbTccPacket.kt:199, RtcpFbCcfbPacket.kt:120). docs/02-media-plane.md:66-69 maps NACK and transport-cc feedback to the pipeline nodes that consume or produce this family.

## Behavior notes

1. `PT = 205` (TransportLayerRtcpFbPacket.kt:28). This is the only content of the file.
2. Header semantics (FMT, media-source SSRC) come from `RtcpFbPacket` (RtcpFbPacket.kt:60-64).

## Rust design

No separate type. The `RtcpFbPacket` enum from the base record matches PT 205 in dispatch. Same rationale as the payload-specific base: the enum is the faithful port.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | A constant and an abstract class; per-packet cost is the base dispatch only |

## Tests and fixtures

No dedicated upstream test; NACK/TCC/CCFB tests exercise the constant. No fixture beyond the base record's dispatch set.

## Open questions

- none.
