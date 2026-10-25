---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt
lang: kt
loc: 410
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006, R-mx-010]
touchpoints: [RTP, RTCP, SRTP, transport-cc]
rust_crates: [tokio]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Stoppable.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/DebugStateMode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpEventNotifier.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpUtil.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/PacketIOActivity.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/PacketHandler.kt]]"
---
## Purpose

`Transceiver` bundles the receive pipeline, the send pipeline, and the state they share for one remote endpoint. It owns the stream information store (SSRCs, payload types, extension maps), the RTCP event notifier, and the SRTP transformers. It is the API class the bridge uses for all packet handling (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:47-59).

## In the system

Two owners construct it. `Endpoint` builds one per endpoint with `TaskPools.CPU_POOL` for both executors, a receiver-output handler, local SSRCs, and a `preProcess` hook for the bitrate controller (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:308-329). `Relay` builds one for packets no `RelayedEndpoint` claims, and swaps the keyframe-cost supplier to its own receiver (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:258-265, 290). docs/02-media-plane.md#6 item 2 names this one-transceiver-per-endpoint model.

Events flow out through `TransceiverEventHandler`, fired synchronously on a CPU pool thread; the owner must move threads itself (Transceiver.kt:73-77, 410). Receive output goes to the handler set by `setIncomingPacketHandler` (Transceiver.kt:201-203); send output to the handler set by `setOutgoingPacketHandler` (Transceiver.kt:209-211).

docs/07-rust-port-architecture.md#4 items 1-4 map this class onto the Rust endpoint task: one tokio task per endpoint transport plus one bounded channel per endpoint, conference state in one actor.

## Behavior notes

1. The constructor takes a receiver executor, a sender executor, a background scheduled executor, a synchronous event handler, a clock, and a `getMidBySsrc` resolver used to stamp MID under SSRC rewriting (Transceiver.kt:61-83).
2. `handleIncomingPacket` stamps `packetIOActivity.lastRtpPacketReceivedInstant` and enqueues on the receiver (Transceiver.kt:181-184). `sendPacket` stamps the sent instant and calls the sender directly (Transceiver.kt:190-193). Both instants feed activity/expiry logic (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/rest/EndpointConnectionStats.kt is downstream; the instants are consumed by PacketIOActivity.kt:50-63 and Endpoint.kt:881).
3. The receiver's locally generated RTCP is injected into the sender through a lambda that warns when a packet reaches 1500 bytes, then wraps it in a `PacketInfo` and calls `rtpSender.processPacket` (Transceiver.kt:127-146).
4. Init wiring: sender bandwidth estimates forward to the event handler; receiver and sender loss listeners feed `EndpointConnectionStats`; the stats object listens to RTCP events and pushes RTT updates back into both pipelines; the keyframe-cost supplier defaults to this transceiver's own receiver (Transceiver.kt:148-166).
5. `setKeyframeCostSupplier` exists because keyframe cost is observable only where the source is received; a relay that receives sources elsewhere replaces the supplier (Transceiver.kt:168-175).
6. `setLocalSsrc` sends one `SetLocalSsrcEvent` to both pipelines (Transceiver.kt:226-230). `addReceiveSsrc`/`removeReceiveSsrc`/`addPayloadType`/`addRtpExtension`/`setExtmapAllowMixed`/`addSsrcAssociation` all write the shared `StreamInformationStoreImpl`, exposed read-only to owners (Transceiver.kt:85-88, 213-221, 258-270, 282-294).
7. `setMediaSources` merges signaled sources into `MediaSources`, then sends `SetMediaSourcesEvent` with the merged and the signaled arrays to the receiver only (Transceiver.kt:241-248). The sender learns nothing here — verified: the only `SetMediaSourcesEvent` consumers are incoming-pipeline nodes (BitrateCalculator.kt:162, VlaReaderNode.kt:55, VideoQualityLayerLookup.kt) and the sender's handleEvent ignores it (RtpSenderImpl.kt:335-345), so no path relies on the sender seeing it.
8. `clearRtpExtensions` is a documented no-op: the TODO notes conflicts when multiple channels call it (Transceiver.kt:273-280).
9. SRTP: `setSrtpInformation(profile, role, keyingMaterial, cryptex)` maps the profile via `SrtpUtil` and creates transformers owned internally; an overload accepts externally owned transformers, which `stop()` then does not close (Transceiver.kt:100-105, 296-325, 371-377). The relay uses the external form for shared transformers (Relay.kt:463-485).
10. `forceMuteAudio`/`forceMuteVideo` gate the receiver (Transceiver.kt:330-344). `requestKeyFrame`, `sendProbing`, and `setFeature`/`isFeatureEnabled` (only the pcap feature exists) delegate to the sender (Transceiver.kt:195, 254-256, 385-396).
11. `getTransceiverStats` aggregates connection stats, receiver stats, and four sender stat snapshots (Transceiver.kt:357-364). `debugState(mode)` aggregates store, media sources, connection stats, and both pipelines (Transceiver.kt:346-352).
12. Lifecycle: `stop()` stops both pipelines and closes internal transformers; `teardown()` additionally tears down nodes and closes queues (Transceiver.kt:371-383).

## Rust design

One `Transceiver` struct per endpoint in `bridge::pipeline` (docs/07-rust-port-architecture.md#3, crate map), owned by the endpoint task. Fields: `receiver: RtpReceiver`, `sender: RtpSender`, `store: StreamInformationStore` behind an `Arc<RwLock>`-free design — the store is written only by owner messages and read on the endpoint task, so it lives in the task and is cloned into snapshots when the conference actor needs it.

- Executors disappear. The receiver and sender each drain a bounded `tokio::mpsc` channel (R-mx-006, docs/07-rust-port-architecture.md#4 item 2). The two upstream executor parameters become two channels; `getMidBySsrc` stays a closure `Arc<dyn Fn(u32) -> Option<String> + Send + Sync>`.
- Events: `TransceiverEventHandler` becomes an mpsc to the conference actor. Upstream fires events synchronously and demands the listener move threads (fact in system); the port makes that ordering explicit. Audio-level events ride the same channel so the speech-activity path cannot block the pipeline (docs/02-media-plane.md#6 item 5).
- RTCP feedback loop stays: the receiver's RTCP sender closure becomes a direct `sender.try_send` on the endpoint task, keeping the 1500-byte warning (fact 3).
- SRTP ownership becomes an enum `SrtpOwnership { Internal(SrtpTransformers), External(Arc<SrtpTransformers>) }` so `stop` closes only what it owns (fact 9).
- The clock stays injected (`quanta` or `std::time::Instant` wrapper) for deterministic tests.
- `debugState`/`getTransceiverStats` render only on request from the stats actor (R-mx-010); serialization never runs per packet.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet are two `Instant` reads plus a queue add on receive, one on send (fact 2) — `std::time::Instant` is a stack value in Rust, so this drops to zero heap allocations for free. No data copy happens here. No locks run inside the class; upstream shares the store by object identity, the port shares by task ownership. No syscalls. At 10x scale the per-endpoint channel bound is what breaks first; its size must mirror upstream's queue-size config. Techniques: S3 below; S1/S4 belong to the node records, not this file.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace per-pipeline dedicated executors with one endpoint task draining bounded mpsc channels | Removes two thread handoffs per packet (queue in, queue out) and thread-pool contention | low | Ordered per-endpoint processing already serializes work; the second executor adds wakeups, not parallelism (docs/10#2 S3, R-mx-006) |
| Events to conference actor via channel instead of synchronous callbacks | Keeps the packet path free of listener work | low | Upstream itself warns listeners run on the packet thread (Transceiver.kt:73-76); a bounded channel bounds listener cost (docs/10#2 S3) |

## Tests and fixtures

No upstream test constructs `Transceiver` directly; coverage comes from the jvb endpoint tests and the module harnesses. Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt` semantics as an integration test over the Rust transceiver (receive then send with SRTP), plus the harnesses listed in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]. Fixtures: PCAP media under `rtp/` as used by that harness. `decision: port` with tests_to_port naming the harness is the written reason: the class has no dedicated unit test upstream.

## Open questions

1. Whether the sender pipeline ever needs `SetMediaSourcesEvent` (fact 7). resolved: no — every `SetMediaSourcesEvent` consumer sits in the incoming pipeline (`BitrateCalculator.kt:162`, `VlaReaderNode.kt:55`, `VideoQualityLayerLookup.kt` in jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/), and `RtpSenderImpl.handleEvent` only handles `SetLocalSsrcEvent` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:335-345), so the Rust sender pipeline can ignore the event.
2. Upstream `getMidBySsrc` is used only with SSRC rewriting enabled (Endpoint.kt:317, 868-872). Whether the mid stamper must also run for relayed endpoints. resolved: no — the relay transceiver is constructed without a `getMidBySsrc` supplier, defaulting to `{ null }` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:258-266; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:82), so MidStamper stamps nothing there; SSRC rewriting is Endpoint-only (`doSsrcRewriting` is an Endpoint constructor param, Endpoint.kt:124). See analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.md (corpus complete).
