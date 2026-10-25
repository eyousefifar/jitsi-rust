---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RedRtpPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/RedRtpPacketTest.kt
lang: kt
loc: 511
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: high
requirements: [R-mx-007]
touchpoints: [RTP, RED redundancy coding]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/RtpPacket.kt]]"
---
## Purpose

The acceptance suite for RFC 2198 RED encapsulation over RTP: block-header parse and write, in-place decapsulation with and without redundancy extraction, construction from a primary plus redundancy list, and truncation handling. Guards the RED path used for audio redundancy and the parser record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt]].

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RedRtpPacketTest.kt:17-363 (class and helper assertions). The Rust port pass replays them.
2. Structure (citation-gate pass, grep-verified): the file declares `RedRtpPacketTest` (RedRtpPacketTest.kt:16), `RtpPacket` (RedRtpPacketTest.kt:362).

## Rust design

Port as unit tests in `crates/bridge` next to the RED module (`crates/bridge/src/rtp/red.rs` test module). Vectors become `const` byte arrays; the decapsulate-then-inspect flows map directly to Rust iterator/assert code. Expect a `RedBlockHeader` enum (Primary/Redundancy) with `TryFrom<&[u8]>`; error cases assert the Rust error type, not Java exceptions.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

This record is the test; the four vectors above form fixture set `rtp/` (RED slice). `tests_to_port` is empty because this file is itself the test being ported.

## Open questions

None.
