---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt
lang: kt
loc: 31
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]"
---

## Purpose

The type tag for "this RTP packet carries audio". It adds no fields and no behavior over `RtpPacket` except a typed `clone()`. Downstream nodes branch on the type to run audio-only logic (silence discarding, audio-level reading, RED handling).

## In the system

`RtpParser` re-types a parsed `RtpPacket` into `RedAudioRtpPacket` when the payload type is RED, otherwise into `AudioRtpPacket` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:49-50). `RtpReceiverImpl` routes `it is AudioRtpPacket` to the audio-path silence discarder (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:238). Other users: `AudioLevelReader` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt:66), `AudioRedHandler` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt:72,144,283), and `OutgoingStatisticsTracker` counts audio packets (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt:53). This is one leaf of the subclass tree the Rust port flattens (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]], `PacketKind`).

## Behavior notes

1. The class adds no state. It only fixes the runtime type (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt:20-24).
2. `clone()` allocates a new buffer with `BYTES_TO_LEAVE_AT_START_OF_PACKET = 10` bytes of headroom plus `BYTES_TO_LEAVE_AT_END_OF_PACKET = 20` tail room, copies the packet into it, and wraps it as a new `AudioRtpPacket` (AudioRtpPacket.kt:26-30; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:620, jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:53-64).

## Rust design

No struct. Audio-ness is `PacketKind::Audio` on the single packet struct of [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]] (docs/07-rust-port-architecture.md#4). Re-typing from parsed RTP to audio becomes a `kind` mutation, which the compiler checks at match sites — replacing `is` checks and `packetAs<T>` casts. `clone()` for audio packets becomes the pooled-buffer clone of `PacketInfo.md`; the 10/20 byte headroom rules must be preserved because RED decapsulation and SRTP tagging rely on them.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates one wrapper object per re-type and one new buffer per clone; the variant model allocates nothing to re-type. (2) `clone()` copies the whole packet (Packet.kt:53-64); the pool + `BytesMut` clone stays for genuine copies but re-typing no longer copies. (3) No locks. (4) No syscalls. (5) At 10x scale, per-re-type allocations are pure garbage-collector pressure. (6) S1 and S4.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Variant tag instead of wrapper subclass for re-typing | Zero allocation and zero copy per parsed audio packet | low | docs/10#2 S1/S4: the type carries no data; a discriminant byte is the whole information content |

## Tests and fixtures

No dedicated upstream unit test exists for this class; that is the written reason for the short list. `AudioRedHandlerTest` exercises the audio typing end to end (RED re-typing, decapsulation back to `AudioRtpPacket`, AudioRedHandlerTest.kt:209,283 behavior) and is the port vehicle. No fixtures needed.

## Open questions

- none
