---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt
lang: kt
loc: 36
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002]
touchpoints: [RTP, RED, Opus]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]]"
---

## Purpose

Shared test fixture for the `org.jitsi.nlj.rtp` tests: one canonical 81-byte Opus RTP packet with an audio-level extension, cloned on each access.

## In the system

Consumed by [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt]] (RED and Opus streams) and [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/node/PacketLossTest.kt]]. It is the audio-side counterpart of `AudioRtpPacket` parsing.

## Behavior notes

1. The packet is PT 111 (Opus), seq `0x7b2b`, timestamp `0x44b2836e`, SSRC `0x16493f2d`, with a one-byte extension block: profile `0xbede`, length 1, ID=1, value `0xbd` (VAD set) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt:3-13).
2. The payload is 65 bytes of Opus data, and the first payload byte is overloaded by tests as a sequence marker (see `createAudioPacket` in AudioRedHandlerTest) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt:15-33; jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt:169-174).
3. `audioPacketBytes` clones the backing array on every read, so tests mutating one packet never corrupt the fixture (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/Utils.kt:35-36).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::test_fixtures` as a `pub const AUDIO_PACKET: [u8; 81]` plus an `audio_packet()` accessor returning a copy. Both RED tests and packet-loss tests import it.

## Performance opportunities

none applies — a test fixture, not on any data path.

## Tests and fixtures

This file is itself the fixture; the 81-byte hex dump is the vector extract (see fact 1). Listed implicitly through the consumers' `tests_to_port`. No binary fixtures.

## Open questions

none
