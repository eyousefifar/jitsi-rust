---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt
lang: kt
loc: 264
kind: source
priority: 1
target: bridge
subsystem: control.relay
status: done
decision: port
risk: medium
requirements: [R-mx-005, R-mx-006, R-mx-007]
touchpoints: [RTP, RTCP]
rust_crates: [tokio, bytes]
perf_items: 1
tests_to_port: []
fixtures_needed: ["relay/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/AudioSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/AudioLevelListener.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---
## Purpose

Handles media received from one remote endpoint over one relay link. It is an `AbstractEndpoint` with a receiver but no sender and no transport of its own: packets arrive through the relay's ICE socket and leave toward local receivers through the conference routing (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt:51-60).

## In the system

Only `Relay.addRemoteEndpoint` constructs it, under `endpointsLock`, and registers it in the relay's SSRC index (relay/Relay.kt:717-758). Media reaches it from `Relay.handleMediaPacket` by SSRC (Relay.kt:613-635). Its receiver output goes to `conference.handleIncomingPacket` with `endpointId` set (RelayedEndpoint.kt:112-119), so the bitrate controller and projection treat it like any local endpoint. The [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]] record cites its feature toggling.

## Behavior notes

1. The `audioSources` setter is load-bearing: it diffs old and new sets against the conference audio subscription manager and registers each SSRC (`streamInformationStore.addReceiveSsrc`, `conference.addEndpointSsrc`) (RelayedEndpoint.kt:61-75). Relayed synthetic sources are suppressed for "All" subscriptions like local sources (comment, RelayedEndpoint.kt:66-68).
2. Its `RtcpEventNotifier` is receive-only: `rtcpPacketSent` throws, and `rtcpPacketReceived` forwards to `relay.rtcpPacketReceived(packet, receivedTime, id)` with the endpoint id so the relay can exclude the origin (RelayedEndpoint.kt:79-90).
3. Locally generated RTCP (RRs, keyframe requests) from this endpoint's receiver is sent through `relay.transceiver.sendPacket` (RelayedEndpoint.kt:101-103), and large packets over 1500 bytes log a warning (RelayedEndpoint.kt:94-100).
4. The receiver keeps the conference local audio/video SSRCs as its local SSRCs via `SetLocalSsrcEvent` (RelayedEndpoint.kt:120-121), mirroring `Endpoint` construction (Endpoint.kt:308-329).
5. Media sources: the setter fires `SetMediaSourcesEvent` into the receiver and registers every encoding SSRC with the store and conference (RelayedEndpoint.kt:170-192). `relayMessageTransportConnected` re-sends all cached `AddReceiverMessage`s when the relay control channel comes up (RelayedEndpoint.kt:164-168).
6. Requests toward the remote bridge: `sendVideoConstraints` sends `AddReceiverMessage` addressed with `RelayConfig.config.relayId` as the requester (RelayedEndpoint.kt:154-162). Keyframe requests are delegated to the relay transceiver (RelayedEndpoint.kt:135-138); the measured keyframe cost stays here (`getKeyframeCost` from the receiver, RelayedEndpoint.kt:140-141) and is what the relay hands to senders' KeyframeRequesters (Relay.kt:293-298).
7. Relayed endpoints are never visitors and never auto-expire (`shouldExpire` false, RelayedEndpoint.kt:129-133); only `Relay.removeRemoteEndpoint`/`Relay.expire` expire them (Relay.kt:786-795, 1083-1085). Expire folds received bytes/packets into `relay.statistics` and tears down the receiver (RelayedEndpoint.kt:214-246).
8. Audio levels flow to `conference.levelChanged` on the receiver thread, same contract as local endpoints (RelayedEndpoint.kt:248-254). BWE events are ignored ("we don't use BWE for relay connections") (RelayedEndpoint.kt:259-262).

## Rust design

`RelayedEndpoint` is the receive half of the endpoint type, instantiated with a relay-link transport instead of an ICE/DTLS pair. In the Rust bridge this argues for one `Endpoint` type with an enum transport source (`Local { ice, dtls }` | `Relayed { link }`), which upstream could not do (the Relay.kt:123 TODO). Keep separate `StreamInformationStore` per relayed endpoint (RelayedEndpoint.kt:77) — signaling is per-endpoint even though payload types come from the relay. The RTCP notifier split (send-throws, receive-forwards) becomes distinct types, matching [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]].

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: none in this class; the receiver pipeline owns them (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]).
2. Copies: zero here; enqueue moves the pooled buffer (RelayedEndpoint.kt:198).
3. Locks per item: none here; the relay's `endpointsLock` is the relay record's problem.
4. Syscalls: none.
5. At 10x scale: the audio-sources diff setter (fact 1) runs per signaling update, not per packet; with large meshes the conference-wide audio-source set is the scaling term, tracked in the audio subscription records.
6. Applied: S3 ownership (endpoint-owned receiver task); nothing else on this path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none beyond the receiver pipeline's own items | - | - | This class is thin glue; hot-path cost lives in RtpReceiverImpl (already covered there) |

## Tests and fixtures

No upstream unit test. Fixture: a relayed-endpoint media trace (RTP + RTCP from a peer bridge through one relay link), plus the AddReceiver re-send on transport connect (facts 5, 6). Under `relay/`.

## Open questions

1. Upstream has a `/* TODO */` at the RTCP-forwarding site (RelayedEndpoint.kt:101). Whether relayed receivers should instead share the relay's RTCP compound scheduler is unresolved upstream; decide during port review, not by inventing behavior now. blocked: upstream TODO at RelayedEndpoint.kt:101 — product call (shared RTCP compound scheduler vs per-receiver forwarding) at the relay port
