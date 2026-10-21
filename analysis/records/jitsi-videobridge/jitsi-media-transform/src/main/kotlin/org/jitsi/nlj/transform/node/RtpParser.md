---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt
lang: kt
kind: source
loc: 79
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002, R-mx-006]
touchpoints: [RTP, RED]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/AudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RedAudioRtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt]]"
---

## Purpose

First media node of the receive pipeline. It reads the RTP payload type, resolves it against the endpoint's negotiated payload types, and re-types the raw packet into the `AudioRtpPacket` / `RedAudioRtpPacket` / `VideoRtpPacket` hierarchy. It drops packets whose payload type is unknown or whose parse fails.

## In the system

`RtpReceiverImpl` builds it once inside the SRTP branch of the receive tree, right before `audioLevelReader.preDecryptNode` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:217, 225). docs/02-media-plane.md:98 lists it as the second receive node. It reads `rtpPayloadTypes` from the shared `ReadOnlyStreamInformationStore` and writes the resolved `PayloadType` and cryptex flag onto `PacketInfo`. Downstream demux keys on the re-typed packet class (`it is AudioRtpPacket`, RtpReceiverImpl.kt:243).

## Behavior notes

1. The payload type is read directly from byte 1 of the raw buffer (`& 0x7F`), before any re-typing (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt:38; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt:96-97).
2. An unknown payload type drops the packet with a debug log; the resolved type is stored on `PacketInfo.payloadType` (RtpParser.kt:40-44).
3. Audio packets become `RedAudioRtpPacket` when the encoding is RED, else `AudioRtpPacket`; video packets become `VideoRtpPacket`; any other media type drops the packet (RtpParser.kt:46-68).
4. A constructor throw (malformed packet) drops the packet with an info log instead of failing the pipeline (RtpParser.kt:52-55, 59-62).
5. Re-typing shares the same buffer, offset, and length: `toOtherType` only calls the new constructor on the existing array, no copy (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:28-29).
6. If the RTP extension profile is 0xC0DE or 0xC2DE (cryptex, E2EE), `PacketInfo.originalHadCryptex` is set (RtpParser.kt:70-72). The constant pair appears only here in the tree.
7. After re-typing, `resetPayloadVerification()` re-baselines the debug payload hash so the verification plugin does not flag the intentional object swap (RtpParser.kt:74; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:186-191).

## Rust design

There is no class hierarchy to re-type into. `PacketInfo.packet` is an enum (`Unparsed` / `Rtp` / typed audio/video variants per the wave-3 packet records); the parser transitions the variant in place while keeping the same pooled buffer handle, which preserves fact 5 (zero copy, R-mx-002 parse-only). The payload-type map lookup stays a `HashMap<u8, PayloadType>` on the endpoint's stream-information store. Unknown type, unrecognized media type, and parse error all map to a silent drop with a `tracing::debug!`/`info!` event; no error propagation, matching facts 2 and 4. The cryptex check reads the 16-bit extension profile at its fixed header offset and sets the same `originalHadCryptex` flag so `AudioLevelReader`'s pre/post split keeps working. Decision `port` with a written test reason below.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet are zero in Kotlin (one byte read plus a constructor over the same array, fact 5); the Rust variant change is also zero. Copies: none. Locks: the payload-type map is read per packet; in Rust it lives behind the endpoint's immutable snapshot (R-mx-006), no lock. Syscalls: none. At 10x scale nothing here grows; the map is bounded by negotiated payload types.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep parse-once discipline: read PT from the raw buffer before constructing, never re-parse the header twice | Avoids duplicate header walks on every packet | low | Checklist item 1-2: the Kotlin constructor chain re-reads header fields during re-typing (RtpPacket.kt:88, 134); a Rust enum transition parses exactly once (docs/10#2 S4) |

## Tests and fixtures

No dedicated upstream test instantiates `RtpParser` (grep over `jitsi-media-transform/src/test` found none); `tests_to_port` is empty for that reason. The Rust port covers it with: an `rtp/` fixture set (audio PT, video PT, RED audio PT, unknown PT, cryptex-profile packet) driven through the node, asserting the typed variant, the stored payload type, and drop behavior for facts 2, 3, 4, and 6.

## Open questions

- Whether any client sends an audio payload type with encoding RED over a profile other than 0xC0DE/0xC2DE cryptex is unknown. Resolve by adding a cryptex RTP fixture when the E2EE records are written.
