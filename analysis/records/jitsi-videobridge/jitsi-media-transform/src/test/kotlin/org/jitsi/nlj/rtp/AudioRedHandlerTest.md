---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt
lang: kt
loc: 272
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP, RED]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt]]"
---

## Purpose

Acceptance test for `AudioRedHandler`. Drives a seven-packet Opus stream (sequence 4 lost) and a matching RED stream through the handler under both RED policies, and checks the exact output stream.

## In the system

Acceptance check for the `AudioRedHandler` record. It uses the shared Opus packet fixture from [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt]] and `RedAudioRtpPacket.builder` to synthesize RED.

## Behavior notes

1. Policy comes from config: `jmt.audio.red.policy=STRIP` and `PROTECT_ALL` (plus `jmt.audio.red.vad-only=false`), each read once at handler construction and asserted on `AudioRedHandler.config.policy` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt:50-52, 90-98).
2. RED payload type is discovered from the stream info store: registered `AudioRedPayloadType(112)` yields `redPayloadType == 112`; no registration yields `null` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt:54-56, 71-72).
3. The RED fixture uses redundancy distance 2: packet i carries packets i-2 and i-1; the sequence-number expectation table for seq 0, 1, 2-3, 5, 6 encodes what a distance-2 encoder must emit when packet 4 was or was not available (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt:182-194, 210-253).
4. STRIP recovers the lost packet (output is 7 Opus packets, PT 111, seq 0..6); a plain Opus input passes through unencapsulated (6 packets, no recovery). PROTECT_ALL forwards RED untouched (PT 112) or encapsulates Opus in RED, but falls back to strip when the target has no RED PT (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt:58-69, 104-115, 117-131, 257-271).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::audio_red::tests` behind the `AudioRedHandler` port. Port as a table-driven test: one Opus fixture, a RED builder, and the two policies as enum inputs. The 8-case policy/target/input matrix and the per-sequence redundancy expectation table are the acceptance checks.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the `AudioRedHandler` record's `tests_to_port`. Vector extracts worth porting: the 81-byte Opus packet (from Utils.kt), RED PT 112, the distance-2 redundancy table, and the STRIP recovery expectation (lost seq 4 reappears, PT 111). No binary fixtures.

## Open questions

none
