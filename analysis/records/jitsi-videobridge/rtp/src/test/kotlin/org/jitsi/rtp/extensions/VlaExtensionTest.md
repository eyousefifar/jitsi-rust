---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/extensions/VlaExtensionTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/extensions/VlaExtensionTest.kt
lang: kt
loc: 372
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP, video layers allocation header extension]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/VlaExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt]]"
---
## Purpose

Pins the parser for the "video layers allocation" RTP header extension (the newer replacement for the runtime layers-allocation mechanism, Chrome 120+). The vectors are hand-built bit patterns that cover single, simulcast, and SVC stream layouts, plus the four malformed-input rejections.

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract — the suite lives at jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/extensions/VlaExtensionTest.kt:30. The Rust port pass replays them.
2. Structure (citation-gate pass, grep-verified): the file declares `parse` (VlaExtensionTest.kt:363), `RawHeaderExtension` (VlaExtensionTest.kt:367).

## Rust design

Port as table-driven unit tests in `crates/bridge` next to the VLA parser (`crates/bridge/src/rtp/vla.rs` test module). The Kotlin nested data classes become Rust structs with `PartialEq`; each context becomes one test function. Error cases assert a Rust parse error type.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

This record is the test; vectors above form the `rtp/` VLA slice. `tests_to_port` is empty because this file is itself the test being ported.

## Open questions

None.
