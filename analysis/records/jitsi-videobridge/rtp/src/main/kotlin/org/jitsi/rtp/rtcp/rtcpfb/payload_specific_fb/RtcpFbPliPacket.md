---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbPliPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbPliPacket.kt
lang: kt
loc: 74
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTCP-FB, PLI]
rust_crates: [bytes]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/KeyframeRequesterTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/PayloadSpecificRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
---

## Purpose

PLI (Picture Loss Indication, RFC 4585 section 6.3.1) packet: PT 206, FMT 1, no FCI, 12 bytes total. It is the bridge's preferred keyframe-request wire format (docs/02-media-plane.md:141: "KeyframeRequester sends a PLI (FIR is the fallback)").

## In the system

`KeyframeRequester` reads `mediaSourceSsrc` from a received PLI (KeyframeRequester.kt:156-162) and builds outgoing PLIs with `RtcpFbPliPacketBuilder(mediaSourceSsrc)` (KeyframeRequester.kt:333-336). `RtcpTermination` forwards PLI toward the conference (RtcpTermination.kt:60-67); `Conference` inspects it for keyframe routing (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:1460-1467); `Relay` extracts `mediaSourceSsrc` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:916, 978). The builder allocates from `BufferPool` (RtcpFbPliPacket.kt:60).

## Behavior notes

1. `FMT = 1`, `SIZE_BYTES = HEADER_SIZE` (12 bytes); the RTCP length field is 2 and there is no FCI (RtcpFbPliPacket.kt:49-50; spec quote at 37-39).
2. The only payload field is the inherited `mediaSourceSsrc` at offset 4, which names the stream that lost pictures (RtcpFbPliPacket.kt:72).
3. The builder writes PT 206, reportCount = 1, and the computed RTCP length (RtcpFbPliPacket.kt:65-73).
4. No cached fields, no lazy parsing: the packet is pure header.

## Rust design

A 12-byte builder function `build_pli(media_source_ssrc: u32) -> [u8; 12]` plus a variant/zero-field struct in the `RtcpFbPacket` enum from the base record. `KeyframeRequester`'s port treats PLI as a unit value carrying only the SSRC. Fixed-size `write` into a pooled buffer, no allocation.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | 12 bytes written once per rate-limited keyframe request (docs/10#4 M5: PLI storms are budgeted upstream); nothing to remove |

## Tests and fixtures

No dedicated PLI unit test upstream; `KeyframeRequesterTest.kt` is the acceptance gate. Fixture `rtcp/pli.bin`: one PLI wire sample and the builder output for a known SSRC.

## Open questions

- none.
