---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt
lang: kt
loc: 218
kind: source
priority: 0
target: bridge
subsystem: media.format
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/format/PayloadTypeEncodingTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
---

## Purpose

Models one RTP payload type from signaling: the 7-bit pt number, encoding name, media type, clock rate, fmtp parameters, and the set of rtcp-fb strings. Subclasses fix known encodings (VP8, VP9, AV1, H264, RTX, Opus, telephone-event, RED) with their default clock rates and channels.

## In the system

Signaling (Colibri2 `<media>` payload-type elements, docs/04 section 9.2) creates these objects. `StreamInformationStoreImpl.addRtpPayloadType` keys them by `pt` byte and recomputes `supportsPli`/`supportsRemb`/`supportsTcc` from the `rtcpFeedbackSet` extensions defined here (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:179-186; PayloadType.kt:26-29). Those flags gate [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]. `RetransmissionSender` reads `RtxPayloadType.associatedPayloadType` to map original pt to RTX pt (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt:53-58). `ProbingDataSender` collects `VideoPayloadType`s for probing headers (ProbingDataSender.kt:73-84).

## Behavior notes

1. `RtcpFeedbackSet` is a set of SDP rtcp-fb strings; helpers match exact literals `"nack pli"`, `"ccm fir"`, `"goog-remb"`, `"transport-cc"` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt:24-29).
2. Base fields: `pt: Byte`, `encoding`, `mediaType`, `clockRate: Int`, `parameters: Map<String,String>`, `rtcpFeedbackSet` copied into a `CopyOnWriteArraySet` (PayloadType.kt:37-64).
3. `PayloadTypeEncoding.createFrom` is case-insensitive, maps `"telephone-event"` specially, and returns `OTHER` for unknown names (PayloadType.kt:98-107). Its `toString` prints `telephone-event` lower-case (PayloadType.kt:110-117).
4. Video subclasses default `clockRate = 90000`; audio defaults `48000` with `channels = 1` (PayloadType.kt:120-126, 160-171). Opus defaults to 2 channels (PayloadType.kt:173-178).
5. `RtxPayloadType` requires parameter `"apt"` and throws at construction without it (PayloadType.kt:152-158).
6. `OtherAudioPayloadType`/`OtherVideoPayloadType` keep the raw encoding name and print it lower-case (PayloadType.kt:201-218).
7. `supportsFir` in the store is not derived from the feedback set; it defaults to true and no caller updates it (StreamInformation.kt:127, 179-186).

## Rust design

Replace the class hierarchy with one immutable struct plus an enum: `struct PayloadType { pt: u8, kind: PayloadTypeKind, clock_rate: u32, channels: u8, parameters: Box<[(String, String)]>, rtcp_fb: RtcpFeedbackFlags }` and `enum PayloadTypeKind { Vp8, Vp9, Av1, H264, Rtx { apt: u8 }, Opus, TelephoneEvent, RedAudio, RedVideo, Other(Box<str>) }`. `RtcpFeedbackFlags` is a bitset with `supports_pli/fir/remb/tcc` as const checks; this replaces the four string-literal set lookups per update (fact 1). Parse from the Colibri2 media types in `crates/protocol` (docs/07 section 3). Construction is signaling-time only, so the upstream concurrent collections (`ConcurrentHashMap`, `CopyOnWriteArraySet`) become plain owned data shared as `Arc<PayloadType>`; the endpoint task is the only reader (R-mx-006). Keep the `apt` requirement as a parse error.

## Performance opportunities

None applies. This is signaling-time data, never on the per-packet path; lookups happen on payload-type change events (RetransmissionSender.kt:53). The bitset in Rust design is a correctness-preserving simplification, not a hot-path win.

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/format/PayloadTypeEncodingTest.kt`: case-insensitive `createFrom` and `OTHER` fallback (lines 27-46). Add a Rust test that every SDP name used by stock clients (docs/04 section 8 caps) maps to the right `PayloadTypeKind`, and that RTX without `apt` fails.

## Open questions

- Whether any stock client sends `ccm fir` without `nack pli` in practice; this decides whether the `supportsFir` default-true behavior (fact 7) is ever load-bearing. Resolve with a `fixtures/rtp` SDP capture from a real conference.
