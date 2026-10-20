---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt
lang: kt
loc: 298
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP, RTCP]
rust_crates: [bytes, tokio]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PacketInfoTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BufferPool.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PacketParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/PcapWriter.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/PayloadVerificationPlugin.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DuplicateTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/PaddingTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RetransmissionRequesterNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
---

## Purpose

The per-packet metadata carrier that travels with one packet through the whole pipeline (docs/02-media-plane.md#4). It wraps a mutable `Packet` (which gets reparsed into more specific types as it moves), plus a fixed set of flags and measurements nodes read and write along the way. It also carries optional debug machinery: an event timeline and payload-verification strings.

## In the system

Constructed at ingress (transport → `Transceiver` → `RtpReceiverImpl.enqueuePacket`, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:293-301) and at synthesis points (e.g. `ProbingDataSender`, which sets `probingInfo` and `packetOrigin`, jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt:150-151, 179). Every `PacketHandler`/node signature takes it (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]). The buffer underneath comes from and returns to `BufferPool`; the queue owns rejected packets and returns their buffers (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/PacketInfoQueue.kt:26-36). `receivedTime` is stamped by the endpoint; `endpointId` by `Endpoint.handleIncomingPacket` for routing (docs/02-media-plane.md#4.1).

## Behavior notes

1. `EventTimeline` is a synchronized list of `(description, Duration)` pairs with a first-event `referenceTime`. It is thread-safe because `StatsKeepingNode` may append an exit event after the packet already moved to another thread's queue; missing exit events are tolerated (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:30-41). `totalDelay()` returns the last entry's delta, or -1 ms with no reference (PacketInfo.kt:69-77).
2. `PacketOrigin` classifies outgoing traffic for stats: `Routed`, `Retransmission`, `Probing`, `Padding`, `Synthesized`, `Misc` (PacketInfo.kt:98-106).
3. `PacketInfo(packet, originalLength = packet.length, timeline = if enabled)`: the timeline exists only when `jmt.debug.packet-timeline.enabled` is set, and payload verification only when `jmt.debug.payload-verification.enabled` is set; both default off (PacketInfo.kt:114-120, 262-269).
4. Field set, with producers: `receivedTime` (transport; setter back-fills `timeline.referenceTime`), `originalHadCryptex` (cryptex parsing), `shouldDiscard` (discardable parsing), `endpointId` (Endpoint), `layeringChanged` (BitrateCalculator on zero→nonzero layer rate), `payloadType` (RtpParser), `audioLevel`/`vad` (AudioLevelReader, RFC 6464 extension: 0-127 in -dBov), `payloadVerification` (debug), `probingInfo` (typed `Any?`, in practice `PacedPacketInfo` for the GoogCC2 probing engine), `packetOrigin` (PacketInfo.kt:121-182; audioLevel doc at 153-159; consumers at GoogCcTransportCcEngine.kt:189 and ProbingDataSender.kt:150-151).
5. `packetAs<T>()` is an unchecked cast of the contained packet to a more specific type; nodes call it after a parse step re-typed the packet (PacketInfo.kt:193-197).
6. `clone()` deep-clones packet, timeline, and every metadata field, including the `onSentActions` list — so a registered action runs for every clone (PacketInfo.kt:199-219).
7. `onSent(action)` registers a closure under `synchronized(this)`; `sent()` drains the list once and invokes each closure, also under lock-swap (PacketInfo.kt:221-260). The sole main-tree user is `TccSeqNumTagger`, which records the transport-cc sequence number at tag time and reports the send to the engine when the packet actually leaves (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt:57).
8. `resetPayloadVerification()` recomputes the verification string after intentional modification (re-typing, SRTP) (PacketInfo.kt:184-191).

## Rust design

`PacketInfo` becomes one struct in `bridge::pipeline`, moved (not shared) stage to stage on the endpoint task (R-mx-006, docs/07-rust-port-architecture.md#4):

```rust
struct PacketInfo {
    buf: PooledBuf,                    // bytes::BytesMut from the pool, S1; headroom rules like upstream
    kind: PacketKind,                  // enum replaces the Packet subclass tree + packetAs<T>
    original_length: u32,
    received_time: Option<Instant>,
    endpoint_id: Option<EndpointId>,   // interned, not String
    origin: PacketOrigin,
    audio_level: Option<u8>, vad: Option<bool>,
    payload_type: Option<PayloadType>,
    should_discard: bool, layering_changed: bool, original_had_cryptex: bool,
    probing: Option<PacedPacketInfo>,  // typed enum replaces Any?
    on_send: OnSendSlot,               // small enum or Option<Box<dyn FnOnce>>, no mutex
}
```

`PacketKind` variants (Rtp, AudioRtp, VideoRtp, Rtcp, ...) replace the reparsing-by-subclass dance: parsing mutates `kind` plus a `parsed: ParsedViews` sidecar with borrowed header views (docs/10#2 S4 zero-copy). `packetAs<T>` disappears — the compiler proves the variant. `onSent` becomes an `Option<OnSendAction>` enum with the one current use (tcc seq report) as a variant; no lock is needed because the endpoint task owns the packet end to end; the clone-then-both-run semantics of fact 6 must be preserved for the RTX/probing copies. Timeline and payload verification become a debug feature gating a `tracing` span, not per-packet state. Buffer ownership: dropping or rejecting a `PacketInfo` returns the buffer to the pool (S1); the queue wrapper keeps upstream's take-ownership-on-reject rule (PacketInfoQueue.kt:26-36).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) upstream allocates a `PacketInfo` plus an `EventTimeline` (when enabled) per packet, and every re-type re-wraps; the struct is one pool-adjacent allocation, or none if it rides the queue entry. (2) Upstream copies the whole buffer on every `Packet.clone()` (Packet.kt buffer copy, jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:42-53); the pooled `BytesMut` + variant design removes all mid-pipeline copies. (3) `onSent`/`sent` take the monitor per packet with an action attached; single-task ownership removes it. (4) No syscalls here. (5) At 10x scale, per-packet boxing and clones are the first wall. (6) Techniques S1 and S4 directly; S3 for ownership.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One pooled buffer per packet for the whole pipeline; re-typing mutates a variant instead of cloning | Removes 1-2 full packet copies per forwarded packet | medium: SRTP tag headroom must mirror `BYTES_TO_LEAVE_AT_END_OF_PACKET` | docs/10#2 S1+S4: copies of ~1200-byte packets at 100k pps are pure memory bandwidth waste |
| Interned `EndpointId` (u32 index) instead of `String` per packet | Removes a string clone per routing hop and per stats tag | low | Endpoint ids repeat for every packet; an index is 4 bytes |
| `onSent` as owned enum slot, no mutex | Removes two synchronized blocks per sent packet with actions | low | docs/10#2 S3: endpoint-task ownership already serializes send completion |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PacketInfoTest.kt` (timeline behavior, clone semantics, metadata copy). Also port `RtpReceiverNoNewBufferTest` from the module tests — it asserts the receive path allocates no new buffers per packet, which is this record's S1 acceptance gate. No wire fixtures needed for the unit tests.

## Open questions

- The clone-fan-out rule for `onSent` (fact 6/7): with an owned enum slot, each clone must carry the action. Confirm every call site that clones after `onSent` registration (currently only TccSeqNumTagger + RTX/probing copies) when those records land.
