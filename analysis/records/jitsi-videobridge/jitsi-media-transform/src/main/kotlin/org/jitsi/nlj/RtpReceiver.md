---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt
lang: kt
loc: 83
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP, RTCP, SRTP]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/EventHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Features.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Stoppable.kt]]"
---

## Purpose

Abstract API of the receive half of a transceiver: an ordered packet queue in, a `packetHandler` callback out, plus the control surface (SRTP keys, features, force-mute, loss listeners, keyframe cost, stats). Defines `RtpReceiverEventHandler`, the callback interface by which the receiver reports audio levels and bandwidth-estimate changes to its owner.

## In the system

Sole implementation: [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]. The holder is `Transceiver`, which wires `packetHandler` to the endpoint and forwards events and features (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:201-202, 385-388). `RtpReceiverEventHandler` is extended by `TransceiverEventHandler` (Transceiver.kt:408-410). `RelayedEndpoint` calls `setFeature` on a receiver for relayed traffic (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt:200-201). The receive pipeline behind this API is the one drawn in docs/02-media-plane.md#4.1.

## Behavior notes

1. The class extends `StatsKeepingPacketHandler` (packet/byte counting is sealed in), plus `EventHandler`, `Stoppable`, and the endpoint-connection-stats listener (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt:26-30).
2. Contract members: `packetHandler` (invoked for packets that survive the whole chain), `enqueuePacket` (thread-safe ingress), `setSrtpTransformers`, `getStats`, `tearDown`, `isReceivingAudio/Video`, `getKeyframeCost(ssrc)`, `addLossListener`, `setFeature`/`isFeatureEnabled`, `forceMuteAudio/Video`, `debugState` (RtpReceiver.kt:32-70).
3. `getKeyframeCost` exposes the measured cost of a keyframe for a source SSRC, used to bound keyframe-request rates (RtpReceiver.kt:57-58); docs/02-media-plane.md#4.4 item 6 and docs/10-performance-playbook.md#4 M5 name this budget discipline.
4. `RtpReceiverEventHandler.audioLevelReceived(sourceSsrc, level)` returns a Boolean (default false) and `bandwidthEstimationChanged(newValue)` has a default no-op, so implementers opt into what they care about (RtpReceiver.kt:73-83). The audio-level Boolean's exact meaning at the caller is covered by the AudioLevelReader record.

## Rust design

Not a trait hierarchy. In `bridge::pipeline` (docs/07-rust-port-architecture.md#4), the receiver is the endpoint task's receive stage: a struct owning the stage list, with the same public operations as plain methods. `packetHandler` becomes a message send to the conference routing actor (or a direct function call into the routing stage on the same task) instead of a settable callback — ownership replaces mutation. The event-handler interface becomes two variants of an `enum RtpReceiverEvent` the receiver emits on its outbound channel. SRTP keys arrive as a message that swaps the decrypt stage's keying material (str0m exposes keying decisions per docs/07-rust-port-architecture.md#3.1). Keep every control operation of fact 2 in the API; they are all exercised by later jvb layers.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): an API surface, no data movement of its own. The costs live in the implementation record. No section 2-4 technique applies here; "none applies" because this file declares behavior only.

## Tests and fixtures

No dedicated upstream test. `decision: port` with reason: abstract API; behavior gates are the implementation's tests (`RtpReceiverNoNewBufferTest`, node tests, and the module harness `RtpReceiverHarness`). No fixtures.

## Open questions

- none
