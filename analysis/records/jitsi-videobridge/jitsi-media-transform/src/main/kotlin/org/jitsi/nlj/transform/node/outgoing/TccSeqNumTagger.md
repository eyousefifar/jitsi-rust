---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt
lang: kt
loc: 79
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, transport-cc]
rust_crates: [bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/TccHeaderExtension.kt]]"
---

## Purpose

Stamps a per-sender transport-cc sequence number on every outgoing video RTP packet and reports each number to the transport-cc engine twice: once when tagged, once when the packet is actually sent. The engine uses the sequence numbers to build the transport-cc feedback packets it sends to the media sender.

## In the system

`RtpSenderImpl` constructs it with the sender's `TransportCcEngine` and places it in the outgoing RTP pipeline after `OutgoingStatisticsTracker` and before `HeaderExtEncoder` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:181-182). The same engine instance is registered as an RTCP listener (RtpSenderImpl.kt:198). The send notification travels through `PacketInfo.onSent`: the endpoint calls `packetInfo.sent()` right before handing the packet to the transport (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:230-246; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:620). When transport-cc is not negotiated, `AbsSendTime` covers the same slot for the legacy feedback path (docs/02-media-plane.md:63).

## Behavior notes

1. The node caches the negotiated transport-cc extension id from the stream store (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt:34, 36-40).
2. The sequence counter starts at 1 and increments once per tagged video packet, monotonically (TccSeqNumTagger.kt:33, 51, 59).
3. Only `VideoRtpPacket` is tagged; audio and other packets pass untouched (TccSeqNumTagger.kt:44-63). This matches libwebrtc, where the media transport-cc sequence space covers video flows (unverified: libwebrtc comparison from docs/09 patterns, not from this repo).
4. The tagger gets an existing transport-cc extension or adds a 2-byte one, then writes the current sequence number (TccSeqNumTagger.kt:48-53; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/TccHeaderExtension.kt:33, 36-41).
5. The engine reference is a `WeakReference`; `mediaPacketTagged` fires immediately, and `mediaPacketSent` fires through the packet's `onSent` callback (TccSeqNumTagger.kt:42, 55-57). Dropped packets therefore never report a send, and cloned packets run the callback per clone (PacketInfo.kt:230-246).
6. `stop()` also stops the transport-cc engine (TccSeqNumTagger.kt:73-76).

## Rust design

A sync `ModifierNode`: `struct TccSeqNumTagger { ext_id: Option<u8>, seq: u16, engine: Weak<TransportCcEngine> }`. The weak reference is unnecessary in Rust ownership terms; the sender pipeline and the engine share one endpoint owner, so hold `Arc` or a borrowed handle and drop the `WeakReference` ceremony. Port the two-phase notification exactly (tagged-now, sent-on-`sent()`), because feedback correctness depends on the actual send time (R-mx-003, docs/10 M4: keep the libwebrtc pacing/feedback profile). The `onSent` closure becomes a boxed callback stored on the packet metadata, mirroring the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]] design.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one 2-byte in-place write per video packet plus one closure registration; the closure allocation can be avoided by storing the tag directly in packet metadata (`Option<u16>` tcc tag) and resolving it in `sent()`. No locks or syscalls. At 10x scale the per-packet closure alloc is the only chaff. S4 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Carry the tcc tag in a fixed packet-metadata field consumed at send time, instead of heap-allocating a closure per packet | Removes one allocation per video packet | low | Checklist item 1: upstream lazily allocates an `ArrayList` per callback registration (PacketInfo.kt:236-242); a fixed slot makes it zero |

## Tests and fixtures

No dedicated upstream test exists (unverified: none found in `src/test/.../outgoing/`). Acceptance: a unit test over three video packets asserting sequential 2-byte extension values and the tagged/sent calls into a mock engine, plus one audio packet passing untouched. Fixture `rtp/`: a golden video packet with a transport-cc extension.

## Open questions

none
