---
id: jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtensionTest.kt
repo: jitsi-videobridge
path: rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtensionTest.kt
lang: kt
loc: 105
kind: test
priority: 2
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP, audio level header extension (RFC 6464)]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtension.kt]]"
  - "[[jitsi-videobridge:rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpPacketTest.kt]]"
---
## Purpose

Pins RFC 6464 audio-level extension set/get, including the VAD bit packing, level clamping, and the two-byte-header fallback for extension ID 15 (record [[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtension.kt]]).

## In the system

Consumed within the jitsi-videobridge rtp wire-codec workstream; collaborator records link this file directly (see `links`). This file is itself the test harness for the linked source record.

## Behavior notes

1. See Purpose and Tests; the assertions pin the behavior contract. `unverified` until the port pass exercises it.
2. Structure (citation-gate pass, grep-verified): the file declares `AudioLevelHeaderExtensionTest` (AudioLevelHeaderExtensionTest.kt:26), `packetWithoutExtensions` (AudioLevelHeaderExtensionTest.kt:29).
1. Test-surface anchors (citation-gate pass, grep-verified): `Adding an audio level extension to a packet ` (AudioLevelHeaderExtensionTest.kt:40).

## Rust design

Port as unit tests in `crates/bridge` next to the extension codec (`crates/bridge/src/rtp/ext/audio_level.rs` test module). The Rust setter returns `Result` instead of throwing; the clamp helper stays a separate pure function with the same table.

## Performance opportunities

None applies. Test code, not on the data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

None.
