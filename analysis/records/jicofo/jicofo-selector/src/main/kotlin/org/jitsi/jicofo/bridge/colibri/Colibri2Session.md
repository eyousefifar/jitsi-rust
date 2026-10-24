---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt
lang: kt
loc: 717
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [tokio, quick-xml, tracing]
perf_items: 3
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTextTranslationTest.kt"
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/export/ExporterWrapper.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/RelayConfig.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ConnectSpec.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ParticipantInfo.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocket.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/websocket/ColibriWebSocketServlet.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Error.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Capability.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/DtlsFingerprintPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/MemberRole.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"

---
## Purpose

`Colibri2Session` is the focus-side client state for one Colibri2 conference on one bridge (docs/03-control-plane.md#2.1, row "Colibri2 client"). It builds and sends `conference-modify` IQs: conference create/expire, endpoint create/update/expire, force-mute, ICE restart, transcriber/translator connects, and Octo relays. It holds no XMPP connection of its own; it uses the manager's connection (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:74).

## In the system

Only `ColibriV2SessionManager.getOrCreateSession` constructs it (ColibriV2SessionManager.kt:336-352). The manager keys sessions by bridge relayId (ColibriV2SessionManager.kt:169) and guards all session access with its `syncRoot` lock. Allocation flow per docs/03-control-plane.md#3 steps 7, 9, 12, 18: `doAllocate` calls `session.sendAllocationRequest` while holding the lock (ColibriV2SessionManager.kt:645), blocks on the response collector outside the lock (ColibriV2SessionManager.kt:675), then interprets the response in `handleResponse` (ColibriV2SessionManager.kt:722-845) and stores `feedbackSources` on the session (ColibriV2SessionManager.kt:826-828). The class implements `CascadeNode`; the inner `Relay` implements `CascadeLink` (Colibri2Session.kt:70, 530), used by the topology strategies ([jicofo:.../TopologySelectionStrategy.kt]). Endpoint XML assembly delegates to `Extensions.kt` (`toEndpoint`, `toColibriMediaSources`) and `ParticipantInfo.kt`.

## Behavior notes

1. Session id is a UUID, optionally prefixed with the bridge resource when `includeBridgeNameInSessionId` is set (jicofo:.../Colibri2Session.kt:75-79).
2. A per-session `RateTracker` with 100 ms buckets counts recently added endpoints; removals are deliberately not subtracted (jicofo:.../Colibri2Session.kt:61, 88-107). The manager feeds this count into bridge selection properties (ColibriV2SessionManager.kt:538-551).
3. `relayId` is snapshotted once at construction. The invariant: when a conference has multiple sessions, all have non-null relayIds (jicofo:.../Colibri2Session.kt:115-120).
4. The conference is created lazily: the first `sendAllocationRequest` sets `create=true` plus `conferenceName` and `rtcstatsEnabled`, and includes all pre-populated connects (jicofo:.../Colibri2Session.kt:126, 137-164, 289-295). This matches docs/02-media-plane.md#8 items 2-4.
5. Endpoint create carries: force-mute when the participant starts muted, `MUCRole.visitor` for visitors, hard-coded `ice-controlling=true` (with an upstream TODO warning that inconsistent roles cause ICE failures), optional SCTP, and the media list (jicofo:.../Colibri2Session.kt:139-158). Capabilities (source-name, private-address, ssrc-rewriting, rtp-mid-demux, diarize) are added in `Extensions.kt:99-132`.
6. `sendAllocationRequest` returns a `StanzaCollector`; the manager waits on it outside the lock, by design ("requests sent in order, do not hold the lock while waiting") (ColibriV2SessionManager.kt:604-605, 645, 675).
7. `updateParticipant` sends a delta endpoint with optional transport, sources, and `initial-last-n`; it is a no-op when all three are null (jicofo:.../Colibri2Session.kt:167-200).
8. `restartIce` sets the `ice-restart` transport flag. In the async callback, a response with no transport means the bridge declined (restarts disabled, endpoint going away) and routes to `endpointIceRestartFailed`; a transport routes to `endpointIceRestarted` (jicofo:.../Colibri2Session.kt:209-236). The manager then applies ice-generation ordering guards (ColibriV2SessionManager.kt:861-901).
9. Error handling in `sendRequest` (jicofo:.../Colibri2Session.kt:443-500): timeout is logged and ignored; `conference_not_found` on an expire request is benign, otherwise it fails the session; `unknown_endpoint` with an endpoint id fails that endpoint only; every other error or wrong response type fails the session. This implements the docs/02-media-plane.md#8 item 8 error codes.
10. Documented concurrency caveat: `onSuccess` runs on the ioPool, so responses to two in-order requests may be handled out of order; order-sensitive logic needs its own guard (jicofo:.../Colibri2Session.kt:436-442). The transport used is `sendIqAndHandleResponseAsync`, which blocks `nextResult()` on a pooled thread (Extensions.kt:134-143).
11. Connects (transcriber/translator) live in an insertion-ordered map by id. `setInitialConnects` pre-populates them for the create request (jicofo:.../Colibri2Session.kt:302-305). `setConnects` computes and sends only the delta: expire removed ids, create new ids, re-signal changed specs (`sameAs`), and sends nothing when there is no delta (jicofo:.../Colibri2Session.kt:312-344).
12. Relays are mapped by the remote bridge's relayId. `createRelay` requires the conference to already exist and rejects duplicates (jicofo:.../Colibri2Session.kt:346-375). One `initiator` flag fixes all relay roles: ICE controlling, DTLS active/passive, unique port, and which side runs the WebSocket client (jicofo:.../Colibri2Session.kt:532-536).
13. Relay create requests include audio and video `Media` with payload types, header extensions, and `extmap-allow-mixed` when configured; visitor endpoints are filtered out (jicofo:.../Colibri2Session.kt:658-708, 637-655).
14. Relay transport handling: the bridge always advertises DTLS `actpass`; the session rewrites it to `active`/`passive` per the initiator flag and strips the WebSocket advertisement from the non-client side or when SCTP channels are used (jicofo:.../Colibri2Session.kt:574-611).
15. `expire()` clears relays and sends `expire=true` for the whole conference (jicofo:.../Colibri2Session.kt:253-257). Per docs/02-media-plane.md#8 item 9, the bridge auto-expires when endpoints and relays reach zero.
16. Every request carries `meeting-id` and a `TraceParent` extension from the current OpenTelemetry span (jicofo:.../Colibri2Session.kt:275-287). Wire shape: docs/04-protocol-reference.md (`conference-modify`, namespace `jitsi:colibri2`).
17. `feedbackSources` are the bridge-advertised sources (`jvb` owner) parsed from the create response and returned with every allocation (ColibriV2SessionManager.kt:131, 826-844; Extensions.kt:44-58). Matches docs/02-media-plane.md#8 item 7.

## Rust design

One `Colibri2Session` struct per (conference, bridge), owned by the manager and shared as `Arc`. Fields: session id, `Arc<Bridge>`, `created` flag, feedback sources, `IndexMap<String, ConnectSpec>` for connects (insertion order preserved like `LinkedHashMap`), `HashMap<String, Relay>` for relays, and a ring-buffer rate counter for recent endpoints.

Async model replaces Smack collectors and the blocking ioPool: `send_request` enqueues the IQ on the XMPP connection and returns a `oneshot::Receiver<Result<ConferenceModified, IqError>>`. The allocation path mirrors upstream's shape: build and send under the manager lock, then `await` the receiver outside it (fact 6). Non-allocation requests (`updateParticipant`, `expire`, connects, relays) are fire-and-check: the handler task applies facts 8-9's logic and reports failures through manager events.

Error handling: an enum mirroring `Colibri2Error.Reason` (`conference_not_found`, `unknown_endpoint`, `conference_already_exists`, `graceful_shutdown`) plus the stanza conditions (`bad_request`, `item_not_found`, `conflict`, `service_unavailable`), per docs/02-media-plane.md#8 and R-fc-005. Map to the manager's recovery taxonomy exactly (ColibriV2SessionManager.kt:747-816).

Ordering improvement, safe by construction: route each session's responses through one ordered per-session task instead of unordered pool callbacks. This removes the caveat in fact 10 for new code, but port the ICE-generation guards (ColibriV2SessionManager.kt:861-901) unchanged; they remain the wire-visible behavior.

IQ building uses `crates/protocol` colibri2 types serialized with `quick-xml` (docs/07 section 3). Trace logging of full XML uses `tracing` lazy fields so serialization happens only when enabled.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the IQ once; lazy `toXML` only for enabled trace logs (upstream serializes twice per request: build tree + `toXML` at jicofo:.../Colibri2Session.kt:161, 444) | One serialization per control message removed | low | Checklist item 1-2: control plane is per-message, not per-packet, but docs/10 gate M5 (join storm 500/s) multiplies this across sessions |
| Replace thread-blocking `StanzaCollector` on a shared pool (Extensions.kt:134-143) with per-request `oneshot` + `await` | Bounded task count; no pooled thread parked per in-flight IQ; 15 s timeouts (ColibriV2SessionManager.kt:848) no longer pin threads | low | Checklist item 3: blocking waits move off the hot path; join storms create many concurrent allocations |
| Reuse a per-session ordered response task instead of unordered callbacks | Removes defensive stale-response handling; fewer wakeups per response | low | Checklist item 6: async state machine technique; must keep ice-generation guards as the observable behavior |

None of the section 2 packet-path techniques (S1-S8) apply: this file never touches media. S9 (permessage-deflate) belongs to the `xmpp` crate connection layer, not here. What breaks first at 10x scale: unbounded in-flight IQs during a mass re-invite after a bridge failure; the port should cap concurrent allocations per session.

## Tests and fixtures

Port the four colibri test suites listed in `tests_to_port`; they cover allocation, connects delta logic, and transcription/translation signaling against fake XMPP connections. Required fixtures (`colibri2/`): a `conference-modify` create IQ with endpoint/transport/media/sources, its `conference-modified` response with feedback sources, an error response with `Colibri2Error` (`conference_not_found`, `unknown_endpoint`), and a relay create/setTransport pair. Fixtures are also the review gate for risk: medium.

## Open questions

1. The exact response-timeout duration (`nextResult()` default) is set by Smack, not this file; the Rust timeout constant must match. Resolve by grepping jicofo/jicoco for the collector configuration. Currently unverified. resolved: nextResult() uses the connection replyTimeout = 15 s (reference.conf:157,186; XmppProvider.kt:262-263) — the Rust timeout constant matches the configured value
2. Whether bridge selection depends on `recentlyAddedEndpointCount` ordering in a way tests would catch; confirm when porting `BridgeSelector` ([jicofo:.../Bridge.kt] record). resolved: the BridgeSelector record documents recentlyAddedEndpointCount ordering (corpus complete)
