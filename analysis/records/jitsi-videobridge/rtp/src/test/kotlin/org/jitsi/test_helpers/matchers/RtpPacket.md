---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/RtpPacket.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/RtpPacket.kt
lang: kt
loc: 56
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-ar-001]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/UnparsedPacket.kt]]"
---
## Purpose

Test infrastructure: the `haveSamePayload` and `haveSameFixedHeader` matchers that let RtpPacketTest and RedRtpPacketTest compare parts of two packets instead of whole buffers (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]). `haveSameFixedHeader` compares exactly `FIXED_HEADER_SIZE_BYTES` (12), so extension-block changes do not mask payload changes and vice versa (jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/RtpPacket.kt:26-56).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
2. Structure (citation-gate pass, grep-verified): the file declares `RtpPacket` (RtpPacket.kt:25), `RtpPacket` (RtpPacket.kt:27).

## Rust design

Port as two small functions in the `crates/bridge` RTP test-support module: `assert_same_payload(a, b)` and `assert_same_fixed_header(a, b)` operating on the Rust packet view. Trivial over slices.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty: infrastructure with no dedicated upstream test; acceptance rides with RtpPacketTest and RedRtpPacketTest.

## Open questions

None.
