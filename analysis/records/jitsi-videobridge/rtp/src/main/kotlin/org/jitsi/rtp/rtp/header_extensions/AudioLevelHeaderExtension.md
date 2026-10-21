---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtension.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtension.kt
lang: kt
loc: 82
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP, ssrc-audio-level]
rust_crates: []
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtensionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
---

## Purpose

Codec for the RFC 6464 `ssrc-audio-level` extension: one data byte holding the VAD bit plus a 7-bit level in -dBov. Static helpers to read, write, and add-to-packet.

## In the system

Incoming: `AudioLevelReader` extracts level and VAD per audio packet for active-speaker detection (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt). The RED path uses it too: `AudioRedHandler` reads the audio level when deciding whether recovered/forwarded audio is silence (import at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt:34, use of `getVad` at :224). There is no bridge-side writer in the default pipeline; `addToPacket` exists for tests and for future stamping.

## Behavior notes

1. One data byte: bit 7 is the V (VAD) flag, bits 0-6 the level in -dBov, 0 loudest (AudioLevelHeaderExtension.kt:35-39, 53-58).
2. `MUTED_LEVEL = 127` is digital silence. The upstream comment documents the libwebrtc convention: Chrome reserves 127 for true silence and reports non-silent audio at or below -127 dBov as 126 (AudioLevelHeaderExtension.kt:41-47). Consumers must compare against 127, not against "quietest expressible".
3. `setAudioLevel` requires the level in 0..127 and at least 1 data byte; it writes one byte (AudioLevelHeaderExtension.kt:53-58).
4. `addToPacket` adds the extension and immediately calls `encodeHeaderExtensions`, instead of leaving it pending. The upstream comment gives the reason: `RtpPacket.clone` shallow-copies the pending list, so pending objects would be shared between clones and later mutation could corrupt other packets (AudioLevelHeaderExtension.kt:60-73; RtpPacket.kt:411-415).
5. `addToPacket` clamps the level to 0..127 with `coerceIn`, while `setAudioLevel` throws outside the range (AudioLevelHeaderExtension.kt:55, 71). Two entry points, two contracts.
6. The header comment notes the extension may legally be encoded as a 1-byte or 2-byte format, but all webrtc clients use 1-byte (AudioLevelHeaderExtension.kt:25). The class only handles the 1-byte data layout; the 1-vs-2-byte block format is `HeaderExtensionHelpers`' concern.

## Rust design

Free functions over the extension byte slice: `fn get_level(buf: &[u8]) -> u8`, `fn get_vad(buf: &[u8]) -> bool`, `fn set_level(buf: &mut [u8], level: u8, vad: bool)`. Constants `LEVEL_SILENCE: u8 = 127`. A `add_to_packet(&mut RtpPacket, ext_id, level, vad)` convenience that ports fact 4's immediate-encode rule; any future Rust path that adds this extension before a clone must encode first. Keep both contracts of fact 5 explicit: one fallible `try_set` and one clamping `add_to_packet`.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: zero. 2. Copies: zero (one byte). 3. Locks: none. 4. Syscalls: none.
5. At 10x scale: one masked load per audio packet. Nothing to improve.
6. Technique: none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Single-byte mask/read on an already in-place buffer; any change is noise (docs/10#5 item 1-2) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtensionTest.kt` (set/get round-trip, VAD bit, range checks). Pure logic; no fixture required (`fixtures_needed` empty).

## Open questions

- none
