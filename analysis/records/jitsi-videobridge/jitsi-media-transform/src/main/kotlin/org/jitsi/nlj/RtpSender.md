---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt
lang: kt
loc: 68
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP, SRTP, transport-cc]
rust_crates: [tokio, str0m]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/EventHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketStreamStatsNode.kt]]"
---

## Purpose

Abstract API of the send half of a transceiver, in the webrtc `RTCRTPSender` sense: it handles outgoing RTP and its control (RTCP, probing, keyframe requests), not RTP only. Declares the control surface: probing, SRTP keys, bandwidth listeners, keyframe requests with a cost budget, stats, retained extensions, and an optional per-packet pre-processor.

## In the system

Sole implementation: [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]] (RtpSenderImpl.kt:77). Holder: `Transceiver`, which forwards probing, keyframe requests, and wires the receiver's keyframe-cost supplier into the sender (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:165, 195, 255-256). `Endpoint` installs the `preProcesor` hook (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:329); `RelayEndpointSender` toggles features on a sender (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt:121-122). The send pipeline behind this API is drawn in docs/02-media-plane.md#4.5.

## Behavior notes

1. The class extends `StatsKeepingPacketHandler`, `EventHandler`, `Stoppable`, and the connection-stats listener, mirroring the receiver (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt:34-38).
2. Probing: `sendProbing(mediaSsrcs, numBytes): Int` returns bytes actually sent; the GoogCC2 engine and `BandwidthProbing` drive it (RtpSender.kt:40; callers at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:334 and jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt:123).
3. Outbound: `onOutgoingPacket(handler)` sets the sink that receives finished packets; bandwidth listeners add/remove on the transport-cc engine; `getStreamStats`/`getPacketStreamStats`/`getTransportCcEngineStats` expose the three stat families (RtpSender.kt:41-47).
4. Keyframes: `requestKeyframe(requesterID, mediaSsrc)` issues PLI/FIR through the `KeyframeRequester`; `setKeyframeCostSupplier` feeds it measured costs; `getKeyframeBudgetStats` aggregates the budget counters for bridge-wide metrics (RtpSender.kt:48-54). This is the sender-side of the keyframe budget discipline (docs/02-media-plane.md#4.4 item 6, docs/10-performance-playbook.md#4 M5).
5. `addRtpExtensionToRetain` marks a header-extension type to survive the "strip un-negotiated extensions" stage (RtpSender.kt:60).
6. `preProcesor` (sic) is an optional `(PacketInfo) -> PacketInfo?` run as the first step of the send pipeline; returning null drops the packet. `RtpSenderImpl` installs it for both RTP and RTCP paths (RtpSender.kt:63-65; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:172, 202).

## Rust design

Same shape as the receiver record: one `SendPipeline` struct on the endpoint task (docs/07-rust-port-architecture.md#4), with these operations as methods. Differences from upstream worth making: `onOutgoingPacket(handler)` becomes the task's fixed final stage that enqueues to the transport writer — no settable callback. `preProcesor` becomes an `Option<Box<dyn Fn(&mut PacketInfo) -> bool>>` set once at endpoint construction (the only installer is Endpoint's preProcess). Bandwidth listeners become subscribers on the transport-cc engine's estimate stream (S7: one timer tick fans out to all). Keyframe cost supply stays a function pointer from the receive side, but as a message into the task rather than a shared closure. Probing returns `usize` bytes sent, same contract.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): API surface only; the per-packet costs live in `RtpSenderImpl` and its nodes (later wave). No section 2-4 technique applies here; "none applies" because this file declares behavior only.

## Tests and fixtures

No dedicated upstream test. `decision: port` with reason: abstract API; acceptance is `RtpSenderImpl`'s harness tests (`RtpSenderHarness`) plus the `KeyframeRequester` tests that cover fact 4. No fixtures.

## Open questions

- Whether any caller other than `Endpoint` installs `preProcesor` in the full tree (relay paths). Resolve when [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]] and the relay records land.
