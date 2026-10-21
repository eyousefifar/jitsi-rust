---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/PayloadSpecificRtcpFbPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/PayloadSpecificRtcpFbPacket.kt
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
touchpoints: [RTCP-FB, REMB, PLI, FIR]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbFirPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbPliPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt]]"
---

## Purpose

Abstract marker for RTCP payload-specific feedback packets: packet type 206 (RFC 4585 section 6.3). It exists so dispatch and type tests can group FIR (4), PLI (1), and REMB (15) under one PT (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/PayloadSpecificRtcpFbPacket.kt:21-30).

## In the system

`RtcpFbPacket.parse` uses `PayloadSpecificRtcpFbPacket.PT` (206) as the second dispatch arm (RtcpFbPacket.kt:61, 85-92). Builders of the three concrete packets stamp `packetType = PT` (RtcpFbFirPacket.kt:111, RtcpFbPliPacket.kt:67, RtcpFbRembPacket.kt:172). The class adds no fields and no behavior.

## Behavior notes

1. `PT = 206` (PayloadSpecificRtcpFbPacket.kt:28). This is the only content of the file.
2. The header semantics (FMT in the report-count field, media-source SSRC at offset 4) are inherited from `RtcpFbPacket` (RtcpFbPacket.kt:60-64).

## Rust design

No separate type. In the `RtcpFbPacket` enum from the base record, 206 is just the PT matched in dispatch. If the port keeps a trait hierarchy for shared behavior, this becomes an empty marker; the faithful port is the enum, per the base record's Rust design.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | A constant and an abstract class; nothing executes per packet beyond the base-class dispatch |

## Tests and fixtures

No dedicated upstream test; the PT constant is exercised by every FIR/PLI/REMB test. No fixture beyond the base record's dispatch set.

## Open questions

- none.
