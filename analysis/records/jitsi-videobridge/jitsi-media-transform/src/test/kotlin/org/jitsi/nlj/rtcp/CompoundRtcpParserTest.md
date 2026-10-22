---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt
lang: kt
loc: 116
kind: test
priority: 2
target: bridge
subsystem: media.rtcp
status: done
decision: port  # this file IS the test
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/node/NodeTestExtensions.kt]]"
---

## Purpose

Kotest spec pinning compound RTCP parse-and-drop semantics: what happens to garbage and to unknown packet types inside a compound, and that nothing partial ever reaches the pipeline.

## In the system

Listed in the `tests_to_port` of `RtcpParsers`. Uses `onOutput` from the node test extensions.

## Behavior notes

1. All-zero data at the head of a compound makes the parser emit nothing — the whole packet drops (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt:61-69).
2. The same holds when the garbage follows a valid BYE: valid prefix does not save the compound (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt:70-77).
3. An unknown-but-well-formed type (V=2, PT=195) parses as `UnsupportedRtcpPacket`, alone or wedged between BYE packets, preserving position (3 packets: BYE, unsupported, BYE) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt:79-107).
4. The BYE fixture is header-only: PT 203, rc 1, SSRC 12345, length 1, no reason (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt:53-58).

## Rust design

Port in `crates/bridge::nlj::rtcp::parsers::tests` as four cases over the ported compound parser: assert `Err/None` for both invalid placements and `Vec` element types plus order for the unsupported cases. Vectors worth extracting: the 16 zero bytes, the 12-byte `80 C3 00 02 ...` unsupported packet, and the 8-byte BYE header. Safe: pins rtp-crate wire behavior already ported.

## Performance opportunities

none applies — a test file.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

Port target: `crates/bridge::nlj::rtcp::parsers::tests::compound`. Inline byte vectors, no fixture files needed.

## Open questions

none
