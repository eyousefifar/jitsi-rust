---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt
lang: kt
loc: 52
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt"]
fixtures_needed: ["rtp/red-audio-packet.bin"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
---

## Purpose

The type tag for an audio RTP packet whose payload is RED-encapsulated (RFC 2198-style block layout, `http://jitsi.org/opus-red`). It owns the one-shot decapsulation API and the shared parser/builder objects the RED handler uses to strip or rebuild encapsulation.

## In the system

`RtpParser` re-types audio packets with the RED payload type into `RedAudioRtpPacket` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:49). `AudioRedHandler` is the only consumer: on the outgoing path to a receiver it either strips (`RedPolicy.STRIP`), or re-encapsulates primary audio plus cached redundancy with `RedAudioRtpPacket.builder` when the receiver supports RED (`NOOP`/`PROTECT_ALL`, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt:193,235-241). Stripping recovers missing redundancy packets as synthesized retransmissions (AudioRedHandler.kt:247-267) and finally re-types the stripped primary back to `AudioRtpPacket` (AudioRedHandler.kt:283). The wire work lives in `RedPacketParser.decapsulate` and `RedPacketBuilder.build` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt:18,35,223,232).

## Behavior notes

1. A private `removed` flag makes decapsulation one-shot; both entry points throw `IllegalStateException` on a second call (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt:28-40).
2. `removeRed()` decapsulates without parsing redundancy blocks; `removeRedAndGetRedundancyPackets()` parses them and returns the redundancy as new `AudioRtpPacket`s (RedAudioRtpPacket.kt:30-40).
3. The companion `parser` is a `RedPacketParser(::AudioRtpPacket)` and `builder` a `RedPacketBuilder(::RedAudioRtpPacket)`; both are static, shared by all instances (RedAudioRtpPacket.kt:48-51).
4. `clone()` clones like the audio base class, with the standard 10-byte start headroom (RedAudioRtpPacket.kt:42-46; headroom at jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:613-620).
5. After a strip, `AudioRedHandler` inserts recovered redundancy into the sent-audio cache and emits it with `PacketOrigin.Synthesized` (AudioRedHandler.kt:247-262).

## Rust design

RED-ness is `PacketKind::RedAudio` on the flattened packet (align [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]). Decapsulation becomes `decapsulate_red(&mut PacketView, parse_redundancy: bool) -> Result<SmallVec<[PacketView; 2]>, RedError>`: the primary is rewritten in place (payload pointer advanced past the RED block headers into the same buffer, S1/S4); redundancy blocks, needed only when the two previous sequence numbers are missing (AudioRedHandler.kt:247-258), get fresh pooled buffers. The one-shot rule becomes a type transition: `kind` moves from `RedAudio` to `Audio` on success, so a second decapsulation is unrepresentable instead of throwing. The parser and builder are plain functions; no static shared state exists to port.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates one list and up to N `AudioRtpPacket` wrappers per decapsulation, plus new buffers per redundancy block (RedPacketParser.kt:35); in place for the primary, allocation only for recovered redundancy. (2) The primary payload is not copied by the handler after decapsulation (it re-types, AudioRedHandler.kt:283); keep that. (3) No locks. (4) No syscalls. (5) At 10x, RED audio is every-packet traffic; per-packet list and wrapper allocation is the wall. (6) S1/S4.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| In-place primary decapsulation; allocate only for recovered redundancy blocks | Removes one list + wrapper allocation per RED audio packet on the strip path | low | docs/10#2 S1: the primary never leaves the buffer; only rare recovery output needs memory |

## Tests and fixtures

Port `AudioRedHandlerTest.kt` — it drives `removeRedAndGetRedundancyPackets` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/AudioRedHandlerTest.kt:209) and covers strip, protect, and synthesized-recovery behavior. Fixture `rtp/red-audio-packet.bin`: one RED/Opus packet with primary plus one redundancy block (wire shape: RED block headers then Opus payloads), the gate for risk: medium.

## Open questions

- The exact RED header layout (`REDPacketBuilder` block encoding, payload type per block) lives in `RedPacketParser.kt`/`RedPacketBuilder.kt` and is cited, not re-derived, here. Resolve details when those `rtp` module records are written.
