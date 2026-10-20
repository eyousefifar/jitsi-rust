---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt
lang: kt
kind: source
loc: 159
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP, audio-level]
rust_crates: [bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtension.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoMuteNode.kt]]"
---

## Purpose

Reads the RFC 6464 ssrc-audio-level header extension from received audio packets and uses it for three discard decisions: drop silence, drop force-muted sources, drop packets the speech-activity ranking rejects. It also copies the sender-reported level and VAD flag onto `PacketInfo` for downstream consumers. It runs twice around the SRTP decrypt node so that non-encrypted silence can be dropped before paying for decryption.

## In the system

`RtpReceiverImpl` constructs one reader and wires its listener to `eventHandler.audioLevelReceived`, the conference speech-activity input (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:117-121; [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt]] contract). `preDecryptNode` sits between `RtpParser` and the SRTP decrypt node; `postDecryptNode` sits right after it (RtpReceiverImpl.kt:217, 225, 227, 231). `forceMute` is set from `forceMuteAudio` (RtpReceiverImpl.kt:319). docs/02-media-plane.md:99 lists AudioLevelReader (pre-decrypt) in the inbound path.

## Behavior notes

1. Two observer nodes share one state object. `preDecryptNode` processes packets with `originalHadCryptex == false`; `postDecryptNode` processes packets with it true, so every packet is handled exactly once on the correct side of decryption (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt:36-40).
2. Moving the read before SRTP lets silence be discarded without decryption; the upstream TODO notes this duplicates header-extension parsing and plans to cache it (RtpReceiverImpl.kt:218-225).
3. The extension ID arrives asynchronously via `onRtpExtensionMapping(SSRC_AUDIO_LEVEL)`; until a mapping exists, nothing is read and nothing is discarded (AudioLevelReader.kt:52-56, 68).
4. Only `AudioRtpPacket` instances are processed; non-audio packets pass untouched (AudioLevelReader.kt:66).
5. Level and VAD come from the one-byte extension: 7-bit level mask, VAD bit 0x80 (AudioLevelReader.kt:72-73; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/AudioLevelHeaderExtension.kt:26-29, 78-83).
6. `MUTED_LEVEL = 127` marks digital silence; libwebrtc reports near-silence as 126, so only true silence triggers the silence path (AudioLevelReader.kt:74, 124; AudioLevelHeaderExtension.kt:40-45).
7. Sender-reported level and VAD are stored on `PacketInfo.audioLevel` / `vad` so consumers such as the mediajson exporter need not re-parse the extension (AudioLevelReader.kt:76-80; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:155-165).
8. Silence beyond the forwarded limit is discarded when `discard-silence` is on: the first `forwarded-silence-packets-limit + 1` silence packets pass the `>` check, later ones get `shouldDiscard` (AudioLevelReader.kt:83-85). Defaults: limit 3, discard-silence true (AudioLevelReader.kt:125-130; jitsi-media-transform/src/main/resources/reference.conf:144-149). The stated purpose is avoiding CNG noise while DTX is enabled (reference.conf:144-145).
9. `forceMute` discards every audio packet of the stream regardless of level (AudioLevelReader.kt:86-88, 50).
10. Otherwise the packet forwards: the silence counter resets to zero on any non-silence packet and increments on forwarded silence (AudioLevelReader.kt:90).
11. The listener receives `(127 - level)`, the positive dBov value, and a `true` return discards the packet as ranking-rejected (AudioLevelReader.kt:91-95).
12. Counters track levels seen, silence/force-mute/ranking discards, and non-silence with and without VAD; they surface in node stats and JSON (AudioLevelReader.kt:102-118, 134-158).

## Rust design

One `AudioLevelReader` struct owned by the receive pipeline, with two thin pipeline stages that share it by mutable borrow, ordered per endpoint task (R-mx-006). The extension ID arrives as a message from the stream-information store rather than a callback. Level/VAD parse stays a two-mask read of one byte. The discard decision tree (facts 8-11) ports exactly, including the forwarded-silence counter semantics, because silence-drop behavior is observable on the wire (receivers stop getting CNG packets after the limit). Storing level/VAD on the packet info keeps the exporter contract. Since the Rust packet is parsed once into a struct, the duplicate parse noted in fact 2 disappears by construction: the header extension is located by the parser stage and the reader only decodes the byte.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations are zero per packet (one cast, one byte decode, counter increments). Copies: none. Locks: none in this class. Syscalls: none. At 10x scale the cost is one branch plus one byte read per audio packet; nothing breaks.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the pre-decrypt silence drop so discarded silence never reaches SRTP | Skips one SRTP decrypt per dropped silence packet; on muted audio with DTX that is most of the stream | low | Checklist item 5: SRTP is the top CPU consumer (docs/10#2 S5); discarding before it is free CPU |
| Parse the audio-level extension once at the parser stage, read the cached value here | Removes the duplicate header-extension walk noted upstream (RtpReceiverImpl.kt:218-225) | low | Checklist item 1-2: same bytes walked twice per audio packet today |

## Tests and fixtures

No dedicated upstream test covers `AudioLevelReader` (grep over `jitsi-media-transform/src/test` found none); `tests_to_port` is empty for that reason. The Rust port covers it from `rtp/` fixtures: audio packets with and without the extension, level 127 vs 126 vs speech, cryptex and non-cryptex profiles, force-mute on/off, and a listener returning true. Asserts: which node handled the packet, `shouldDiscard` per fact 8/9/11, the forwarded-silence counter reset of fact 10, and the stored level/VAD of fact 7.

## Open questions

- Whether the ranking listener may reorder relative to the pre/post split (a cryptex stream is only seen post-decrypt, so its silence always pays decryption) matters for parity. Resolve when the speech-activity records are written. Currently unverified.
