---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/UnsupportedRtcpFbPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/UnsupportedRtcpFbPacket.kt
lang: kt
loc: 29
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP-FB]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
---

## Purpose

Placeholder type for an RTCP feedback packet whose (PT, FMT) pair is valid per the spec but not implemented. It keeps the raw buffer so the packet can still be counted, logged, and dropped cleanly instead of throwing (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt:81, 90; UnsupportedRtcpFbPacket.kt:19-27).

## In the system

`RtcpFbPacket.parse` constructs it as the fallback of both dispatch arms (RtcpFbPacket.kt:81, 90). `RtcpTermination` matches it explicitly, logs the type and FMT once per packet, and forwards nothing (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:88-93). It is the FB-family counterpart of `UnsupportedRtcpPacket` for unknown RTCP types (RtcpPacket.kt:96-99).

## Behavior notes

1. It adds no fields and no parsing. It inherits `mediaSourceSsrc` and the header accessors (UnsupportedRtcpFbPacket.kt:23-27).
2. `clone` copies the underlying bytes; the type carries no cached state (UnsupportedRtcpFbPacket.kt:28).
3. Wire-safe: the packet is never modified and never re-emitted by the bridge.

## Rust design

A variant `RtcpFbPacket::Unsupported { pt: u8, fmt: u8 }` in the enum from the [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]] record. No dedicated struct. The termination node logs `tracing::debug!` with the pair. Nothing else changes; this preserves wire compatibility because unknown feedback types stay non-fatal (R-mx-006: the pipeline must keep running).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | The type is a two-field value; there is no allocation, copy, lock, or syscall to remove (UnsupportedRtcpFbPacket.kt:23-28) |

## Tests and fixtures

No upstream unit test targets this class. The `rtcp/` fixture set should include one unknown-FMT FB packet (for example PT 206 FMT 3) asserting parse yields `Unsupported` and the pipeline drops it. That covers the port.

## Open questions

- none.
