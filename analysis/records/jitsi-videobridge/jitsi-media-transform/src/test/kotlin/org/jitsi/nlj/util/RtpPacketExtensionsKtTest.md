---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt
lang: kt
loc: 76
kind: test
priority: 2
target: bridge
subsystem: media.util
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RtpPacketExtensions.kt]]"
---
## Purpose

Tests `RtpPacket.shiftPayloadRight(n)`: making room at the payload start without corrupting the header.

## In the system

Tests the extension function in `RtpPacketExtensions.kt` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RtpPacketExtensions.kt]]), used when nodes prepend header extensions.

## Behavior notes

1. Input is a literal 12-byte header (V=2, PT=111, seq 5807, ts 1710483662, SSRC 0x320f223a) plus a 12-byte payload `01..0c` with no extra room in the buffer (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt:32-47).
2. After `shiftPayloadRight(2)`, every header field is unchanged and the payload reads `01 02` followed by the original 12 bytes — the shift leaves stale bytes before the original payload start (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt:50-73).
1. Structure (citation-gate pass, grep-verified): the file declares `RtpPacketExtensionsKtTest` (RtpPacketExtensionsKtTest.kt:28).

## Rust design

Port as `crates/bridge::util::rtp_packet_extensions::tests`. Keep the literal header/payload vectors; assert header fields and the new payload window. Note for the port: the Rust packet type must define shift semantics on its own buffer (grow or error when there is no room).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::rtp_packet_extensions::tests`. Vectors: the header literal and the shifted-payload expectation (`0x01 0x02 ++ payload`). No fixtures.

## Open questions

none
