---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt
lang: kt
loc: 243
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-007]
touchpoints: [RTP, RTCP, transport-cc]
rust_crates: [tokio]
perf_items: 2
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ReceiveSsrcStore.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociationStore.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/SsrcAssociation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtpExtensions.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/DebugStateMode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtEncoder.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/HeaderExtStripper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/AbsSendTime.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/AudioRedHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/AudioLevelReader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/RtpParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
---

## Purpose

The per-endpoint configuration snapshot for one transceiver: negotiated RTP header extension mappings, RTP payload types, `extmap-allow-mixed`, SSRC associations, and receive SSRCs. It publishes this state through a read-only interface and notifies registered nodes whenever a mapping changes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:45-98).

## In the system

`Transceiver` constructs the store and exposes a read-only view; it passes the writable store into `RtpReceiverImpl` and `RtpSenderImpl`, which register their pipeline nodes on it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:87-88, 122, 142). The relay side also constructs its own store per relayed endpoint (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayedEndpoint.kt:77; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayEndpointSender.kt:60). Signaling writes flow in through the same `Transceiver` methods (Transceiver.kt:215-293). The per-node consumers and the extension types they register for: `TccGeneratorNode` (transport-cc, payload types), `RemoteBandwidthEstimator` (abs-send-time, payload types), `AudioLevelReader` (ssrc-audio-level), `VlaReaderNode` (VLA), `VideoParser` (AV1 dependency descriptor), `RtxHandler` (payload types), `HeaderExtEncoder` (extmap-allow-mixed), `HeaderExtStripper` (all negotiated extensions), `AbsSendTime` (abs-send-time), `TccSeqNumTagger` (transport-cc), `MidStamper` (MID), `RetransmissionSender` (payload types), `ProbingDataSender` (payload types), `AudioRedHandler` (payload types, ssrc-audio-level) (TccGeneratorNode.kt:76-79; RemoteBandwidthEstimator.kt:81-85; AudioLevelReader.kt:53; VlaReaderNode.kt:47; VideoParser.kt:65; RtxHandler.kt:52; HeaderExtEncoder.kt:34; HeaderExtStripper.kt:38-45; AbsSendTime.kt:32; TccSeqNumTagger.kt:37; MidStamper.kt:46; RetransmissionSender.kt:53; ProbingDataSender.kt:73; AudioRedHandler.kt:63-66). The `supports*` flags gate feedback generation in `KeyframeRequester` and `RembHandler` (KeyframeRequester, RembHandler records). Extension IDs are one-byte RTP header extension IDs, so this file owns wire-visible values for R-mx-003 and the AV1 DD path of R-mx-007.

## Behavior notes

1. `ReadOnlyStreamInformationStore` exposes the extension list plus `onRtpExtensionMapping(type, handler)`; a handler receives the current id on registration, the new id on remap, and null when the mapping is cleared (StreamInformation.kt:35-58, 146-158).
2. Payload types are exposed as a `Map<Byte, PayloadType>` plus `onRtpPayloadTypesChanged(handler)`, fired with the whole current map on every add or clear and on registration (StreamInformation.kt:41, 54-55, 180-205).
3. `extmapAllowMixed` defaults false; `setExtmapAllowMixed` fires handlers only on an actual change; `onExtmapAllowMixedChanged` fires the handler with the current value at registration (StreamInformation.kt:160-178).
4. SSRC lookups are asymmetric by design, per the NOTE(brian) comment: local associations answer secondary-to-primary, remote associations answer primary-to-secondary by type (StreamInformation.kt:207-213).
5. `receiveSsrcs` and `primaryMediaSsrcs` delegate to an owned [[jitsi-videobridge:.../util/ReceiveSsrcStore.kt]] built on the local association store (StreamInformation.kt:115-122).
6. `addSsrcAssociation` dispatches `LocalSsrcAssociation` to the local store and `RemoteSsrcAssociation` to the remote store (StreamInformation.kt:215-220).
7. `supportsPli`, `supportsRemb`, `supportsTcc` are recomputed by scanning every payload type's rtcp-fb set on each add or clear, because the code is not payload-type aware. `supportsFir` is always true (StreamInformation.kt:124-137, 180-198).
8. `addRtpExtensionMapping` appends and fires only that type's handlers with the id; duplicate registrations of the same type accumulate entries (StreamInformation.kt:139-144).
9. `clearRtpExtensions` empties the list and fires every handler with null (StreamInformation.kt:146-151).
10. `addRtpPayloadType` inserts, recomputes the support flags, then fires handlers with the full map (StreamInformation.kt:180-188).
11. Concurrency: one lock guards extensions and extmap handlers, another guards payload types; the collections themselves are concurrent (`CopyOnWriteArrayList`, `ConcurrentHashMap`) (StreamInformation.kt:101-113).
12. `debugState` emits supports flags, extension id-to-type, and payload types; FULL mode adds both association stores and the receive SSRC store (StreamInformation.kt:226-242).

## Rust design

One `StreamInformationStore` struct per endpoint, owned by the endpoint task; the read-only view becomes `Arc<StreamInformationStore>` or a borrow, with no interior locks (single-task ownership per R-mx-006 replaces fact 11's two locks).

- Extension mappings: `HashMap<RtpExtensionType, u8>` plus an ordered list of negotiated `RtpExtension` values.
- Payload types: `HashMap<u8, PayloadType>` with cached `supports_pli/remb/tcc` bools recomputed on change (fact 7).
- Change notification: one `tokio::sync::watch` channel per concern (extension id per type, payload-type snapshot, extmap-allow-mixed). `watch` reproduces fact 1's register-and-replay semantics: a new receiver immediately sees the current value, and a cleared mapping sends `None`. Nodes keep a receiver and refresh in `borrow_and_update` style, or the store pushes into per-node slots directly.
- SSRC associations and receive SSRCs: the ported structs from the SsrcAssociationStore, SsrcAssociation, and ReceiveSsrcStore records (facts 4-6).
- Safety of the change: the wire behavior (which id each extension uses, which feedback types fire) is unchanged; only the notification mechanism changes.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: upstream nodes re-read maps per packet, but this file itself allocates only on signaling (map rebuilds, handler lists). Zero per packet.
2. Copies: none on the packet path.
3. Locks per item: facts 1-2 handler fan-out runs per signaling change, not per packet; reads by nodes are lock-free thanks to the concurrent collections (fact 11).
4. Syscalls: none.
5. At 10x scale, the risk is stale snapshots after renegotiation; `watch` gives each node a cheap current-value read.
6. S3 (channel-based, per-endpoint ownership) applies to the notification design.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `watch` channels instead of handler lists for mapping changes | Per-packet reads become one atomic load in each node; no closure dispatch | low | extension-id lookups happen per packet in ~14 nodes; they must not walk handler lists (docs/10#2 S3) |
| Cache support flags instead of scanning payload types on read | Removes an O(payload types) scan on every feedback decision | low | upstream already caches on write (fact 7); the port must keep the cache, not the scan |

## Tests and fixtures

Written reason for the empty list: no upstream unit test targets this file. Its behavior is pinned by the consumer suites: `RetransmissionSenderTest` (RTX payload types), `TccGeneratorNode` tests (transport-cc id), `HeaderExtEncoder` tests (extmap-allow-mixed), and the module factories. Add a Rust unit test at port time covering facts 1-3, 7, and 9 (replay on registration, null on clear, support-flag recomputation, clear propagation). No wire fixtures needed.

## Open questions

- Fact 8 allows duplicate entries of the same extension type. Whether any signaling path triggers it is unverified; the Rust port uses a per-type map, which would collapse duplicates. Resolve by checking the Colibri2 signaling records when written.
- The handler invocation order across the two locks (extensions versus payload types) is unobserved; if any node depends on cross-concern ordering, the `watch` split changes it. Resolve by re-reading consumer records before the port.
