---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PacketUtils.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/util/PacketUtils.kt
lang: kt
loc: 32
kind: source
priority: 2
target: bridge
subsystem: media.transport
status: done
decision: port
risk: low
requirements: [R-mx-008]
touchpoints: [DTLS]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt]]"
---
## Purpose

The DTLS-vs-RTP demux predicate for the single-port model: a first byte in 20..63 means
"this is a DTLS record".

## In the system

`Endpoint` and `Relay` call it on every incoming ICE datagram to route DTLS to the DTLS
transport and everything else into RTP parsing
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:472-475;
jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:392).
`rtp` has a parallel extension on `Packet`
(jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt).

## Behavior notes

1. The check is `first byte in 20..63` (inclusive), covering the DTLS content-type range
   20-23 plus reserved values 24-63; empty buffers return false
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PacketUtils.kt:23-32).

## Rust design

Port as `fn looks_like_dtls(buf: &[u8]) -> bool` next to the single-port demuxer
(R-mx-008). One byte compare on the received slice, no copy.

## Performance opportunities

none applies — one byte compare per received datagram.

## Tests and fixtures

No upstream test; `tests_to_port` empty. Decision `port` reason: covered by the demux
tests of the single-port listener port (boundary values 19, 20, 63, 64).

## Open questions

- none
