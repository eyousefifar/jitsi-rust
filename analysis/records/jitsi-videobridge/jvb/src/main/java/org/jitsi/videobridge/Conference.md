---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/Conference.java
lang: java
loc: 2017
kind: source
priority: 1
target: bridge
subsystem: control.conference
status: done
decision: port
risk: high
requirements: [R-mx-005, R-mx-006, R-mx-009]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2", "colibri websocket JSON", "RTP", "RTCP", "PLI", "FIR"]
rust_crates: [tokio, dashmap, tracing, serde_json]
perf_items: 3
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTests.kt"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt"
fixtures_needed: ["colibri2/", "rtp/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/ConferenceSpeechActivity.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EncodingsManager.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EndpointMessageTransport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/PotentialPacketHandler.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/ColibriQueue.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AudioSubscriptionManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/LoudestConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/relay/RelayedPacketInfo.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
---
## Purpose

`Conference` is the bridge-side conference object. It owns the endpoint and relay maps, routes every inbound packet to the handlers that want it, serializes colibri2 requests through a per-conference queue, and drives speech activity, LastN ordering, and pre-emptive keyframes. It is the meeting point of the media path and the control path. Deep material lives in the sidecar [Conference-notes.md](Conference-notes.md).

## In the system

`Videobridge` constructs and owns conferences (Videobridge.java:146-166); it is the only caller of `expire()` (Conference.java:748). The focus side reaches it through `Colibri2ConferenceHandler`, which Conference constructs in its own constructor (Conference.java:339). Colibri requests arrive from `Videobridge.handleColibriRequest` and wait in `ColibriQueue` (Conference.java:340, 450-459).

Packets enter via `Endpoint.handleIncomingPacket` (Endpoint.kt:846-856) and `Relay.handleIncomingPacket` (Relay.kt:642-652), both after the endpoint transceiver receive pipeline ([jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]). Outbound fan-out calls `wants()`/`send()` on `Endpoint`, `Relay`, and exporter handlers through `PotentialPacketHandler` (Conference.java:1371-1436). The accept decisions themselves live in `BitrateController` (Endpoint.kt:1005-1035) — this record links them and does not re-derive them.

Speech activity is delegated to `ConferenceSpeechActivity`; its listener callbacks broadcast `DominantSpeakerMessage` and trigger the pre-emptive keyframe (Conference.java:626-709, 1989-2005). Synthetic (bridge-generated) audio is injected by `ExporterEventHandlerImpl.handleMediaEvent` and re-enters through `handleIncomingPacket` (Conference.java:1719-1813). Wire counterparts: the bridge-channel messages (`BridgeChannelMessage.kt`, client side [[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]) and colibri2 IQs (docs/03-control-plane.md#3, steps 7-18).

## Behavior notes

1. Endpoint state: `endpointsById` (all endpoints) plus `endpointsCache` (local `Endpoint`s only, "iterated for each RTP packet"), kept in sync under `endpointsCacheLock`; additions must synchronize on the map itself (Conference.java:80-105, 971-986).
2. Constructor: builds the `ColibriQueue`, `ConferenceSpeechActivity`, a 3-second `updateLastNEndpoints` timer (Conference.java:345-358), the connection status monitor (361-362), and caches `routeLoudestOnly` "because it's accessed on every packet" (214-217).
3. Colibri request handling: expired conference answers `conference_not_found` immediately (396-403); otherwise it delegates to `colibri2Handler.handleConferenceModifyIQ`, measures processing delay (warns over 100 ms), invokes the response callback, and expires the conference when the handler says so (407-422).
4. `enqueueColibriRequest` on a closed queue answers `conference_not_found` itself (450-459); `ColibriQueue.releasePacket` does the same for requests still queued at expire (ColibriQueue.kt:63-85).
5. Messaging helpers: `sendMessage` fans out to endpoints plus optionally every relay; `sendMessageFromRelay` filters relays by `meshId` so a message does not loop back to its mesh (492-552).
6. `requestKeyframe(requesterID, endpointID, mediaSsrc)` resolves the remote endpoint and forwards (562-574). `Endpoint.requestKeyframe` then applies the `KeyframeRequester` budget ([jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]) — port that budget there, not here.
7. Pre-emptive keyframe: on a dominant-speaker change with more than two endpoints, it schedules `requestKeyframe` on the new dominant speaker after `maxReceiverRtt - senderRtt + 10ms`, and suppresses it (metric-counted) when no on-stage source is a camera (639-646, 654-709).
8. `expire()`: CAS on `expired` (748-753), closes the queue (758), stops monitor and timer (760-766), then takes the `endpointsById`/`relaysById` monitors to guarantee no concurrent addition completes after the check in `addEndpoints`/`createRelay` (768-777, 1189-1219, 930-938), expires all endpoints and relays (780-781), and updates lifetime metrics (785-799).
9. Endpoint creation throws `ConferenceExpiredException` on an expired conference and duplicates by id; construction happens outside the lock, insertion under it (867-913). Relays follow the same pattern (916-941).
10. `endpointExpired` removes the endpoint, refreshes the cache, notifies all other endpoints and relays, removes its SSRC mappings and audio subscriptions, and updates speech activity (1141-1171).
11. `shouldExpire`: zero endpoints, no multi-mesh relays, and older than 20 s (1343-1349). Driven by `VideobridgeExpireThread`.
12. `sendOut` is the outbound fan-out: one pass over `endpointsCache`, then relays, then exporter handlers; it clones the `PacketInfo` for every handler but the last, skips the source endpoint (except synthetic sources), and returns the buffer to `ByteBufferPool` when nobody wants the packet (1371-1436).
13. `handleIncomingPacket`: RTP goes to `sendOut` (1454-1458); PLI/FIR are routed to the media owner — via `unmapRtcpFbSsrc` when the sender uses SSRC rewriting, else a linear `findEndpointByReceiveSSRC` scan ("we could make this faster with a map") (1460-1515); an RTCP feedback with no reachable target is dropped, which also filters relay self-echo (1500-1510).
14. `levelChanged` gates loudest-only audio routing: synthetic sources always pass; the dominant speaker passes when `alwaysRouteDominant`; else the energy rank must be under `numLoudest`; explicit "include" subscriptions override the drop (1531-1575). Ranking math lives in `ConferenceSpeechActivity`/`DominantSpeakerIdentification`.
15. Synthetic audio injection (`handleMediaEvent`): builds an Opus RTP packet in a pooled buffer with standard head/tail room, sets PT/seq/timestamp/SSRC, optionally adds the RFC 6464 audio-level extension, leaves the endpoint id unset so there is no self-echo suppression, and re-enters `handleIncomingPacket` (1719-1813).
16. `getOpusPayloadType` and `getAudioLevelExtensionId` are lazily cached conference-wide because payload types and extension ids are never rewritten, so they are uniform across endpoints (1901-1947, 269-292).
17. `endpointMessageTransportConnected` reports the endpoint to the connection status monitor and sends the current recent-speakers list to the new client (1228-1245).
18. `isP2p`/`isInactive` are heuristics used for stats only (1663-1675).

## Rust design

One `Conference` per bridge, owned by the bridge registry behind a `tokio::sync::Mutex`-free design: a `HashMap<String, ConferenceHandle>` in `Videobridge` where `ConferenceHandle` is an `Arc` to a struct with interior mutability split by concern.

- Endpoint tables: `endpointsById` becomes a `RwLock<HashMap<String, Arc<AbstractEndpoint>>>`; `endpointsCache` becomes an `arc_swap::ArcSwap<Vec<Arc<Endpoint>>>` refreshed on membership change, preserving the "read on every packet without a lock" property (fact 1, fact 12). The upstream `synchronized(endpointsById) {}` expire handshake (fact 8) becomes a write lock held across the expired-flag store.
- Expiry: one `AtomicBool` `expired` checked as a fast path in the colibri request handler and before every map insert; the queue close is a `tokio::sync::mpsc` close whose receiver answers `conference_not_found` for anything left, matching `ColibriQueue.releasePacket` semantics.
- Colibri queue: an `mpsc` unbounded channel processed by one task per conference; responses go back through the request's `oneshot`. The per-conference serialization and the 100 ms warn threshold (fact 3) are preserved.
- Fan-out: `send_out` takes `&PacketInfo`, calls `wants` on each candidate, and clones the packet (a cheap `Bytes` handle after the S1/S4 discipline of docs/10-performance-playbook.md#2) for all but the last receiver. PLI/FIR routing keeps the rewrite-aware path (fact 13); the SSRC-to-endpoint map replaces the linear scan only if it preserves the "SSRC moved" warning semantics (Conference.java:1264-1271).
- Synthetic audio injection stays a separate function over the same `send_out`, with the buffer built from the pool (fact 15).
- Errors: `ConferenceExpiredException` becomes a typed error returned by `create_local_endpoint`/`create_relay`; no panics on expiry races.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5) for the packet path (`sendOut`, `handleIncomingPacket`, `levelChanged`):

1. Allocations per packet: one `PacketInfo.clone()` per extra receiver (1397, 1408, 1421); zero with `Bytes`-handle clones. `findEndpointByReceiveSSRC` allocates a stream pipeline per PLI/FIR (810-816).
2. Copies: one shallow copy per extra receiver; acceptable, per S4 the payload itself is never copied.
3. Locks per packet: `endpointsCache` is read lock-free (snapshot list, Conference.java:1045-1048); `endpointsBySsrc` and `relaysById` values() iterate a `ConcurrentHashMap` per packet (1402). Keep the snapshot pattern; make the relay map a snapshot too.
4. Syscalls: none in this file; sends happen in endpoint tasks.
5. At 10x scale (100+ endpoints): `sendOut` is O(endpoints) `wants` calls per packet — this dominates; the linear PLI/FIR SSRC scan is O(endpoints) but rare. What breaks first is per-`wants` work in `BitrateController`, not here.
6. Applied techniques: S1 (pool buffer returned when no handler wants the packet, 1433-1435), S3 (lock-free snapshot reads), S7 (the 3 s LastN timer is already batched). None of S2/S5/S6/S8/S9 apply: no sockets, no crypto, no JSON on this path.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Bytes`-handle packet clones instead of deep `PacketInfo.clone()` | One shallow refcount bump per extra receiver | low | Checklist 1-2: the clone exists only because two tasks need the buffer; `Bytes` makes it O(1) (docs/10#2 S1) |
| Map SSRC to endpoint at `addEndpointSsrc` time (already maintained, 1264-1271) and use it for PLI/FIR lookup | Removes O(endpoints) scan per PLI/FIR; PLI storms stay cheap | low | Checklist 5: M5 (doc 02 4.4) makes PLI cost a budgeted resource; the upstream comment concedes the scan is a shortcut (1486) |
| Snapshot `relaysById` like `endpointsCache` | Removes concurrent-map iteration overhead per packet in relayed conferences | low | Checklist 3: the map mutates only on relay create/expire, never per packet |

## Tests and fixtures

Port `ConferenceTests.kt` (endpoint add/expire, shouldExpire timing, p2p heuristics) and `ConferenceColibriQueueTest.kt` (expired-conference answers, queue close semantics). Fixtures: a `conference-modify` create IQ and response (`colibri2/`) to drive `handleConferenceModifyIQ` end to end, and one forwarded video packet trace (`rtp/`) to assert `sendOut` clone/return-buffer behavior across two receivers. Risk is high because this object owns expiry races; the fixtures above are the gate.

## Open questions

1. `EndpointConnectionStatusMonitor` (Conference.java:231-232, 361-362) event timing must be pinned before the Rust monitor task is written. resolved: see analysis/records/jitsi-videobridge/jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.md (corpus complete) — one fixed-delay task per conference on `ep-connection-status.check-interval`, idempotent start, first-transfer timeout then inactivity flips with broadcast (its facts 1-8).
2. Whether `handleConferenceModifyIQ` may also be called synchronously outside the queue in production paths (javadoc says "exposed for the cases when it needs to be done synchronously", Conference.java:576-593). resolved: yes, exactly one production caller — the REST v2 path: `Conferences.java:167` calls `videobridge.handleConferenceModifyIq` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.java:167; Videobridge.java:307) which reaches `Conference.handleConferenceModifyIQ` directly on the HTTP thread (Conference.java:587), so the pending-request check must stay mandatory; see analysis/records/jitsi-videobridge/jvb/src/main/java/org/jitsi/videobridge/rest/root/colibri/v2/conferences/Conferences.md (corpus complete).
