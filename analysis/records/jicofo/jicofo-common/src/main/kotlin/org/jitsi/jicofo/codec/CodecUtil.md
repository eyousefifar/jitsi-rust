---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt
lang: kt
loc: 326
kind: source
priority: 2
target: focus
subsystem: focus.jingle.codec
status: done
decision: port
risk: medium
requirements: [R-fc-004]
touchpoints: ["Jingle (XEP-0166)", "RTP over Jingle (XEP-0167)"]
rust_crates: []
perf_items: 1
tests_to_port: ["jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt"]
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtcpFbPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ParameterPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt]]"
---
## Purpose

Builds the payload-type, RTCP-feedback, and RTP header-extension lists that the focus signals in two places: the Jingle offer to each participant and the colibri2 channel description to the bridge (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt:30-282). Everything it emits is wire-visible to stock clients.

## In the system

Two callers. `JingleOfferFactory` builds the per-participant offer: video payloads then video extmaps (jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java:137-138), audio extmaps then audio payloads (JingleOfferFactory.java:157-158), passing per-participant `OfferOptions` set by `ParticipantInviteRunnable.createOffer` (jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:289-300). `Colibri2Session` builds bridge channel payloads with default options (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:669-680). All values come from [jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecConfig.kt].

## Behavior notes

1. Video payload order is AV1, VP8, H264, VP9, then RTX payloads for AV1, VP8, VP9, H264 (jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/CodecUtil.kt:33-133). Every enabled codec gets clock rate 90000.
2. H264 is capitalized "H264" on purpose: older Chrome fails to enable h264 if the encoding name is lowercase; and H264 always carries fmtp `profile-level-id=42e01f;level-asymmetry-allowed=1;packetization-mode=1;` (CodecUtil.kt:47-53).
3. Every video codec gets rtcp-fb `ccm fir`, `nack`, `nack pli`; `goog-remb` only when the codec's `enableRemb` and `options.remb` are set; `transport-cc` only when `config.tcc.enabled() && options.tcc` (CodecUtil.kt:291-308).
4. Each RTX payload carries fmtp `apt=<base pt>` (CodecUtil.kt:71, 89, 109, 129). AV1, VP8, and VP9 RTX also get `ccm fir`/`nack`/`nack pli` (CodecUtil.kt:74-80, 94-100, 114-120); H264 RTX gets only the apt parameter (CodecUtil.kt:124-132).
5. Audio: RED is offered BEFORE Opus with the same 48000 clock and 2 channels so RED is the selected codec, with RFC 2198 fmtp `<opusPt>/<opusPt>` (CodecUtil.kt:140-153). RED is included only when `opus.red.enabled() && options.opusRed` (CodecUtil.kt:143).
6. Opus is 48000, channels always 2, fmtp `minptime=<n>`; `useinbandfec=1` only when inband FEC is on AND RED is not enabled, to avoid double FEC (CodecUtil.kt:155-167). transport-cc feedback per fact 3's option gate (CodecUtil.kt:168-171). `telephone-event/8000` follows when enabled (CodecUtil.kt:173-176).
7. Audio header extensions, in order: ssrc-audio-level (`urn:ietf:params:rtp-hdrext:ssrc-audio-level`), sdes:mid, transport-cc (URI `http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01`) (CodecUtil.kt:182-205).
8. Video header extensions, in order: video-layers-allocation00, AV1 dependency descriptor, toffset, sdes:mid, abs-send-time, framemarking, video-content-type, sdes:rtp-stream-id, transport-cc (CodecUtil.kt:206-282). Each gated by its `RtpExtensionConfig.enabled` (or the `enabled()` gate where the call site uses it) plus `options.tcc` for transport-cc.
9. The functions are pure: config in, extension objects out. No state, no I/O (CodecUtil.kt:28-309; imports 22-25 name the jitsi-xmpp-extensions types).

## Rust design

Port as pure functions in `crates/protocol` over the jingle model, used by `crates/focus`: `video_payload_types(options, cfg) -> Vec<PayloadType>`, `audio_payload_types(...)`, `audio_hdr_exts(...)`, `video_hdr_exts(...)`, each returning typed structs (id, name, clockrate, channels, fmtp params, rtcp-fb list) that the protocol crate serializes. Preserve facts 1-8 exactly: order, URIs, fmtp strings, and the option gates are wire contract. The XML element types come from the protocol crate's jingle module (see the JingleOfferFactory record's design). Offer building returns `Result` because disabled-codec `pt()` lookups can fail (CodecConfig fact 1).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Precompute the payload/extmap lists per `OfferOptions` variant at startup instead of rebuilding per invite | Fewer allocations per join; matters at the docs/10 M5 join-storm gate (500/s) | low | Checklist item 1 (docs/10-performance-playbook.md#5): the lists depend only on (config, 7 boolean options); cache keyed by the option bits, invalidate on config change |

## Tests and fixtures

Port `jicofo-common/src/test/kotlin/org/jitsi/jicofo/codec/CodecUtilTest.kt` (worklist item `jicofo:.../codec/CodecUtilTest.kt`): per-codec presence/absence, pt override, rtx apt pairing, feedback sets, and the header-extension sets. Fixture `jingle/session-initiate.xml` (shared with the JingleOfferFactory record) validates the serialized result against a stock-client offer. Required for risk: medium because these strings and orders are the negotiation contract.

## Open questions

1. Default pt/id values from `jicofo-common/src/main/resources/reference.conf` (same resolution as the CodecConfig record's open question 1). resolved: same reference.conf set as the CodecConfig record's question 1 (jicofo-common/src/main/resources/reference.conf:5-101)
2. Whether the bridge validates the payload list strictly or tolerates the focus offering codecs the bridge disabled; resolve during M2 colibri2 conformance (affects how hard the gates must be). blocked: needs the M2 colibri2 conformance replay (bridge payload-list tolerance)
