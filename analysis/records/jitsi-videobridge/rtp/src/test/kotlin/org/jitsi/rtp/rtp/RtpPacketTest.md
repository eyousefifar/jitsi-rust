---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt
lang: kt
loc: 982
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: high
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP, RTP header extension (one-byte), RTP header extension (two-byte), cryptex]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/HeaderExtensionHelpers.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/test_helpers/matchers/RtpPacket.kt]]"
---
## Purpose

The acceptance suite for the RTP wire model: parse, in-place mutation, and re-encode of the fixed header and all three header-extension profiles (one-byte 0xBEDE, two-byte 0x1000, cryptex 0xC0DE). It is the primary guard for the zero-copy `RtpPacket` design (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt:44-945 (class and packet fixtures). The Rust port pass replays them.
2. Structure (citation-gate pass, grep-verified): the file declares `RtpPacketTest` (RtpPacketTest.kt:43), `PaddingOnlyPacket` (RtpPacketTest.kt:939).

## Rust design

Port as `#[cfg(test)]` unit tests next to the Rust `RtpPacket` in `crates/bridge` (`crates/bridge/src/rtp/packet.rs` test module). Byte literals become `const` arrays in a shared `rtp` test-support module. The `InstancePerLeaf` isolation becomes fresh packet construction per test; kotest matchers become `assert_eq!` on slices plus the ported `sanityCheck`. Every context above maps to one or two Rust tests; keep the 0..255 padding loop.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

This record is the test; the Rust target is the unit-test module named above. Fixture set `rtp/` needs the four byte vectors cited above; no external capture is required. `tests_to_port` is empty because this file is itself the test being ported.

## Open questions

None.
