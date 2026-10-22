---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt
lang: kt
loc: 188
kind: source
priority: 1
target: bridge
subsystem: control.relay
status: done
decision: port
risk: medium
requirements: [R-mx-005, R-mx-006]
touchpoints: [SRTP, RTCP]
rust_crates: [tokio, bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["relay/", "rtcp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/QueueStats.kt]]"
---

## Purpose

Sends media from one local endpoint to one remote relay. It is the send half of the relay cluster: one `RtpSenderImpl` (outgoing RTCP pipeline, header rewriting inputs) per (relay, local endpoint), with no receiver and no BWE (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt:49-51).

## In the system

Only `Relay.getOrCreateRelaySender` constructs it, on the first outbound packet carrying that `endpointId` (relay/Relay.kt:797-822). `Relay.send` routes packets with an endpoint id here; packets without one go to the relay transceiver (Relay.kt:993-999). `Relay.endpointExpired` expires the sender when the local endpoint leaves (Relay.kt:1001-1004). The [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]] record documents the feature toggles this class exposes.

## Behavior notes

1. Its `RtcpEventNotifier` registers one listener with `external = true`; `rtcpPacketReceived` throws `IllegalStateException` (a sender never receives), and `rtcpPacketSent` forwards to `relay.rtcpPacketSent(packet, id)` (RelayEndpointSender.kt:62-73). The `external=true` flag is the cascade loop guard shared with [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]].
2. The wrapped `RtpSenderImpl` gets the sender's own notifier and stream information store, so outgoing RTCP (PLI/FIR forwarded toward the remote bridge) runs through the sender's KeyframeRequester with its own rate limits (RelayEndpointSender.kt:75-90; confirmed by Relay.kt:1059-1062 comment).
3. Outgoing SRTP packets queue on a per-sender `PacketInfoQueue` on the IO pool, sized by `TransportConfig.queueSize`, and drain into the shared `relay.doSendSrtp` (RelayEndpointSender.kt:96-103; Relay.kt:668-679). Queue errors increment sender-specific and global queue metrics (RelayEndpointSender.kt:161-187).
4. Signaling application is delegated to the `StreamInformationStore`: `addPayloadType`, `addRtpExtension`, `setExtmapAllowMixed` (RelayEndpointSender.kt:107-110). SRTP transformers and the keyframe-cost supplier are setters from `Relay` (RelayEndpointSender.kt:112-119; Relay.kt:811-816).
5. `getOutgoingStats` exposes the sender's packet-stream stats; `Relay.outgoingBitrateBps`/`outgoingPacketRate` sum them (RelayEndpointSender.kt:125; Relay.kt:1018-1024).
6. `expire` is idempotent: it folds lifetime bytes/packets into `relay.statistics` and stops the sender and its queue (RelayEndpointSender.kt:134-159).

## Rust design

`RelayEndpointSender` becomes a small struct per (relay link, endpoint): one send-pipeline handle (the same module `Endpoint` uses for its sender half), a `StreamInformationStore` clone of the relay-signaled payloads/extensions, and one bounded `mpsc` to the relay's SRTP send task. The throwing `rtcpPacketReceived` becomes a compile-time split: the Rust type for a sender exposes only `notify_rtcp_sent`. Keep the keyframe-cost supplier indirection; relayed keyframe costs come from the receiving `RelayedEndpoint` (Relay.kt:293-298), not from this sender.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: none in this class (pure delegation); the queue adds one `PacketInfo` reference, not a copy.
2. Copies: zero; buffers move to the shared SRTP queue and out through `iceTransport.send` (Relay.kt:668-679).
3. Locks per item: none here; the queue handoff is the only synchronization.
4. Syscalls: none (the relay's send task owns the socket write).
5. At 10x scale: one queue per (relay, endpoint) multiplies queues; the port shares one send task per relay (facts 3, 6) so queue count stays at one per relay.
6. Applied: S3 (channel handoff). Others do not apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace per-sender `PacketInfoQueue` with an mpsc into the single relay send task | Fewer queue objects and wakeups per relay; same ordering | low | Checklist items 3-4: the upstream queue exists per sender but drains into the same socket; one task per relay keeps ordering and drops per-packet scheduling (S3) |

## Tests and fixtures

No upstream unit test. Fixtures: a relay send trace (SRTP packets toward a peer bridge) and an RTCP PLI forwarded from a local receiver through this sender, exercising the sender's own KeyframeRequester limits (fact 2). Both live under `relay/` and `rtcp/`.

## Open questions

none.
