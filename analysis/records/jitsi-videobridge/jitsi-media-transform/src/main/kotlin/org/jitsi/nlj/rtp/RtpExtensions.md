---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt
lang: kt
loc: 123
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-007]
touchpoints: [RTP, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtpExtensionTypeTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]]"
---

## Purpose

Defines the RTP header-extension vocabulary of the bridge: the `RtpExtension` pair (signalled id plus type) and the `RtpExtensionType` enum of the 13 extension URIs the bridge recognizes. `createFromUri` maps a signalled URI to a type or returns null.

## In the system

Signaling entry: `Colibri2ConferenceHandler` converts a Colibri2 `RTPHdrExtPacketExtension` into `RtpExtension(id, createFromUri(uri))` and pushes it to the endpoint (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:257,392-394), through `Endpoint.addRtpExtension` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:563) and `Transceiver.addRtpExtension` into the stream-information store (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:268-271). Pipeline nodes subscribe per type and receive the negotiated id: `TRANSPORT_CC` (TccSeqNumTagger.kt:19, TccGeneratorNode.kt:20), `ABS_SEND_TIME` (AbsSendTime.kt:19, RemoteBandwidthEstimator.kt:21), `SSRC_AUDIO_LEVEL` (AudioLevelReader.kt:23, AudioRedHandler.kt:66), `AV1_DEPENDENCY_DESCRIPTOR` (VideoParser.kt:65, HeaderExtStripper.kt:45), `VLA` (VlaReaderNode.kt:23), `MID` (MidStamper.kt:19); the subscription API is `onRtpExtensionMapping` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:52). docs/04-protocol-reference.md:130 lists the wire-level extension set.

## Behavior notes

1. `RtpExtension` is the signalled (id, type) pair; the id is the one-byte-extension id from SDP (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt:23-32).
2. The enum carries exact URIs (RtpExtensions.kt:39-117): `CSRC_AUDIO_LEVEL` `urn:ietf:params:rtp-hdrext:csrc-audio-level` (RFC 6465), `SSRC_AUDIO_LEVEL` `urn:ietf:params:rtp-hdrext:ssrc-audio-level` (RFC 6464), `ABS_SEND_TIME` `http://www.webrtc.org/experiments/rtp-hdrext/abs-send-time`, `FRAME_MARKING` `http://tools.ietf.org/html/draft-ietf-avtext-framemarking-07`, `ORIGINAL_HEADER_BLOCK` `urn:ietf:params:rtp-hdrext:ohb`, `TRANSPORT_CC` `http://www.ietf.org/id/draft-holmer-rmcat-transport-wide-cc-extensions-01`, `RTP_STREAM_ID` `urn:ietf:params:rtp-hdrext:sdes:rtp-stream-id`, `TOF` `urn:ietf:params:rtp-hdrext:toffset` (RFC 5450), `VIDEO_CONTENT_TYPE`, `VIDEO_ORIENTATION` `urn:3gpp:video-orientation`, `AV1_DEPENDENCY_DESCRIPTOR`, `VLA` `...video-layers-allocation00`, `MID` `urn:ietf:params:rtp-hdrext:sdes:mid` (RFC 8843/9143).
3. `createFromUri` returns null for any URI outside the table (RtpExtensions.kt:119-122). Unknown extensions therefore never get a mapping, and nodes keep `null` ids.
4. The `TRANSPORT_CC` URI is draft `-01` (RtpExtensions.kt:77). The generated feedback packets follow the same draft (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]] header comment).

## Rust design

`enum RtpExtensionType` with a `const fn uri(&self) -> &'static str`, and `create_from_uri(&str) -> Option<RtpExtensionType>` as a `match` on the exact strings — byte-equal, no allocation. `struct RtpExtension { id: u8, ext_type: RtpExtensionType }`. The per-endpoint negotiated mappings live in the stream-information store as `EnumMap<RtpExtensionType, Option<u8>>`; nodes read them at signaling time. The URI strings are wire data: they must match exactly, including the `draft-ietf-avtext-framemarking-07` version (fact 2). Put the type in `bridge::pipeline` or `crates/protocol` if the focus needs it for SDP; the bridge is the only consumer today.

## Performance opportunities

None applies. The mapping is built at signaling time and read once per mapping change; no per-packet work happens in this file (the per-packet extension reads live in the nodes, e.g. `getHeaderExtension(tccExtId)` in TccSeqNumTagger.kt:46-47). docs/10-performance-playbook.md#5 items 1-4 do not touch this code.

## Tests and fixtures

Port `RtpExtensionTypeTest.kt`: URI round-trip through `createFromUri` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtpExtensionTypeTest.kt:22-30). Extend it in Rust to assert all 13 URIs and a null for an unknown URI (fact 3 has no upstream assertion). No fixtures needed.

## Open questions

- `FRAME_MARKING` and `ORIGINAL_HEADER_BLOCK` are declared but no current node subscribes to them (grep of `onRtpExtensionMapping` call sites). Confirm whether any code outside `jitsi-media-transform` reads them before deciding to keep them; keeping is harmless and preserves the URI table.
