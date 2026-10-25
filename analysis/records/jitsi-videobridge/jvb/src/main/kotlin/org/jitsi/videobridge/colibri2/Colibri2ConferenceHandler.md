---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt
lang: kt
kind: source
loc: 597
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: [R-mx-009]
touchpoints: ["conference-modify@jitsi:colibri2", "conference-modified@jitsi:colibri2"]
rust_crates: [tokio, quick-xml, tracing]
perf_items: 2
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt"]
fixtures_needed: ["colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Endpoints.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceModificationIQ.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/EncodingsManager.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/IqProcessingException.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/dcsctp/DcSctpTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/sctp/SctpConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Relay.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Capability.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Error.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifyIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Media.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ForceMute.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connect.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/Connects.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/InitialLastN.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceGroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
---
## Purpose

The bridge-side server for Colibri2. It turns one `conference-modify` IQ into a `conference-modified` IQ (or an error IQ) plus an "expire the conference" flag. It creates, updates, and expires endpoints and relays, applies media/sources/transport diffs, force-mute, initial-last-n, and ICE restarts. This is the server counterpart of jicofo's `Colibri2Session` ([R-mx-009], docs/03-control-plane.md#3 steps 7-18, docs/04-protocol-reference.md#4).

## In the system

`Conference` constructs exactly one handler (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java:205, 339). Two entry points call `handleConferenceModifyIQ`: `handleColibriRequest`, which drains the per-conference `colibriQueue` and invokes the IQ callback (Conference.java:384-425), and the synchronous `handleConferenceModifyIQ`, used by tests and REST (Conference.java:581-593). The caller answers the IQ, measures processing delay (warn above 100 ms), and calls `videobridge.expireConference` when the flag is set (Conference.java:408-417).

The handler mutates the conference model: `Conference.createLocalEndpoint` (Conference.java:867-891), `Conference.createRelay` (Conference.java:916), `applyConnects` (Conference.java:1438-1440). Endpoint fields it drives are defined in `Endpoint.kt`; relay handling delegates to `Relay.kt`. Errors are built by `Colibri2Util.kt` from exception types in `IqProcessingException.kt`. The client side is [jicofo:.../Colibri2Session.kt]; its error contract (fact 9 of that record) must match this file's error taxonomy exactly.

## Behavior notes

1. Return contract: a pair of (response IQ, expire flag). Independently of success, if the request is not a create and leaves zero endpoints and zero relays, the handler sets expire — unless colibri requests are still pending, because a queued request may re-add an endpoint (Colibri2ConferenceHandler.kt:66-83).
2. Happy path order: validate, then per-endpoint handling, `connects`, per-relay handling, and feedback sources on create (Colibri2ConferenceHandler.kt:85-122).
3. Error taxonomy maps exception to stanza: `ConferenceExpiredException` -> `conference_not_found` item_not_found; `UnknownEndpointException` -> item_not_found plus an `unknown_endpoint` `Colibri2Error` and the endpoint id; `FeatureNotImplementedException` -> feature_not_implemented; any `IqProcessingException` -> its condition and message (Colibri2ConferenceHandler.kt:123-142). These are the codes of docs/02-media-plane.md#8 item 8.
4. Feedback sources `jvb-a0` (audio, `conference.localAudioSsrc`) and `jvb-v0` (video, `conference.localVideoSsrc`) are included when the request creates the conference or creates any endpoint, so jicofo can process responses out of order without losing them (Colibri2ConferenceHandler.kt:115-120, 144-169; docs/02-media-plane.md#8 item 7).
5. `validateRequest` restrictions: endpoints and relays cannot mix in one request; more than one endpoint is allowed only when every one has no create/media/transport/sources (expire or force-mute batches); more than one relay is rejected outright (Colibri2ConferenceHandler.kt:556-581).
6. Unknown endpoint or relay ids are ignored when the request only expires or force-mutes (else the errors of fact 3 fire) (Colibri2ConferenceHandler.kt:584-597, 241-247, 431-438).
7. Endpoint create: conflict if the id exists; `<transport>` required; `CAP_SOURCE_NAME_SUPPORT` mandatory; ssrc-rewriting and private-address capabilities read directly; MID demux requires ssrc-rewriting; visitor comes from `mucRole == visitor`; diarize from the endpoint attribute (Colibri2ConferenceHandler.kt:187-236).
8. Endpoint create with `<sctp>`: requires `SctpConfig.enabled` else feature_not_implemented; role must be SERVER or absent; port must be absent or 5000, else bad_request; then `createSctpConnection()` (Colibri2ConferenceHandler.kt:214-235; DcSctpTransport.kt:138).
9. Media handling is add-only (upstream TODO: no removal): payload types and RTP header extensions are added, unrecognized ones are logged and dropped, `extmap-allow-mixed` is set from presence. Media is never echoed in the response (Colibri2ConferenceHandler.kt:249-264).
10. `acceptAudio`/`acceptVideo` are recomputed from the installed payload types after media handling (Colibri2ConferenceHandler.kt:266-271).
11. `initial-last-n` and the ICE-ufrag/pwd/candidates transport info are applied when present (Colibri2ConferenceHandler.kt:273-277).
12. Sources: a visitor with media sources is bad_request. Each source is added as a receive SSRC. Source groups map FID->RTX and FEC-FEC, SIM is skipped, groups under two sources are dropped. Video sources are rebuilt through `MediaSourceFactory` (signaling sources with no video clears the video sources). Audio sources become `AudioSourceDesc` (Colibri2ConferenceHandler.kt:279-311, 364-390).
13. Force-mute applies audio/video flags to the endpoint (Colibri2ConferenceHandler.kt:313-315).
14. ICE restart runs last, after everything that can throw: arming a restart rotates credentials and starts a timeout, so failing the request after arming would strand the bridge. A refused restart is signaled only by omitting `<transport>` for that endpoint in the response; STARTED and KEEP_EXISTING both include a transport (rotated or unchanged credentials), UNAVAILABLE includes none (Colibri2ConferenceHandler.kt:317-359).
15. A response transport is included on endpoint create, or when a restart started or kept the existing agent; when SCTP was signaled, the response carries port 5000 and role SERVER (Colibri2ConferenceHandler.kt:345-359).
16. Relay create: conflict on existing id, `<transport>` required, then `Conference.createRelay(id, meshId, iceControlling, useUniquePort)` (Colibri2ConferenceHandler.kt:411-429). Relays require `RelayConfig.enabled` and WebSocket-or-SCTP enabled, else feature_not_implemented (Colibri2ConferenceHandler.kt:99-113).
17. Unknown relay id is bad_request, deliberately not item_not_found (upstream TODO: MUC error-code conflict) (Colibri2ConferenceHandler.kt:431-438).
18. Relay SCTP: same port rule as endpoints; the response role mirrors the requested role (CLIENT<->SERVER) (Colibri2ConferenceHandler.kt:440-475).
19. Relay remote endpoints: expire removes, create adds (collecting new endpoints), update updates; source groups feed the same SSRC-association path. New endpoints are added to the conference in one `addEndpoints` call, because each add re-runs bandwidth allocation; on `ConferenceExpiredException` the added endpoints are removed from the relay before rethrowing (Colibri2ConferenceHandler.kt:494-524).
20. Relay-side source parsing: audio sources with no SSRCs are dropped with a warning; video goes through `MediaSourceFactory`; other media types are dropped (Colibri2ConferenceHandler.kt:530-554).

## Rust design

Lives in the `bridge` crate control plane, one per conference actor. The conference actor owns its colibri2 request queue (the port of `colibriQueue`), so the handler becomes a method on the conference state, not a shared object. No locks: the actor serializes requests, which also removes the pending-request race of fact 1's escape hatch — keep the pending-request check anyway, because the REST path may bypass the queue (unverified).

- Input/output types come from `crates/protocol` colibri2 models (`quick-xml`), per docs/07-rust-port-architecture.md#3.2.
- Return type: `struct ConferenceModifyOutcome { response: Iq, expire: bool }`. The error type is a Rust enum with one variant per stanza condition plus `unknown_endpoint(String)`; render to the exact `Colibri2Error` reasons of `Colibri2Util.kt` ([R-mx-009]).
- The exception-driven control flow becomes `Result` propagation. The ordering rules are behavior, not style: media before accept-flags (fact 10), transport-info before ICE restart, restart last (fact 14). Keep them.
- The ICE-restart refusal protocol (absence of `<transport>`, fact 14) is wire-visible and must be ported verbatim; it pairs with jicofo's fallback-to-re-invite ([jicofo:.../Colibri2Session.kt] fact 8).
- Errors are logged per fact 3's severity split (item_not_found is a warning, others are errors).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): this file is per-control-message, never per-packet. Allocations: many small builder objects per request; acceptable on the control path. Copies: XML serialization once per response. Locks: none in this class; the conference's internal synchronization is out of scope here. Syscalls: none. At 10x scale (join storm), the cost is dominated by endpoint creation, not this handler; queue delay is measured upstream (Conference.java:409-415) and the port should keep that metric.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Serialize the response XML lazily, only when the trace level is enabled | One serialization per control message removed under load | low | Checklist item 2: copies per unit of work; upstream logs the full response XML every request (Conference.java:416) |
| Batch `addEndpoints` for relay updates exactly as upstream (one allocation re-run) | Avoids N bandwidth-allocation re-runs per relay modify | low | Checklist item 5 at 10x: allocation is the expensive step; upstream already batches (Colibri2ConferenceHandler.kt:494-496) |

Section 2 packet techniques (S1-S8) do not apply; S6 is bridge-channel JSON, not this IQ path.

## Tests and fixtures

Port `Colibri2ConferenceHandlerTest.kt` (covers the conference-expired-during-relay-add rollback, facts 3 and 19) and `ConferenceColibriQueueTest.kt` (queue semantics around the handler). Fixtures `colibri2/`: one create-conference+endpoint `conference-modify` with its `conference-modified` (transport, SCTP port 5000 role SERVER, feedback sources), one force-mute batch over unknown ids (ignored), one error IQ per fact 3 condition, and one relay create with mirrored SCTP role. These fixtures also gate the jicofo side cross-repo.

## Open questions

1. Whether the REST path (`PATCH /colibri/v2/conferences`) calls the handler synchronously outside `colibriQueue`, which would keep the pending-request check mandatory. Resolve by reading the REST root handler when its record is written. Currently unverified. resolved: the REST PATCH path does NOT go through ColibriQueue: Conferences.java:122-160 deserializes and calls videobridge directly (getVideobridgeIqResponseAsJson), so the handler's synchronous REST entry keeps the pending-request check mandatory
2. The exact set of Colibri2Endpoint fields marked "TODO: handle" upstream (relay feedback sources, Colibri2ConferenceHandler.kt:526) that stock jicofo actually sends. Resolve by grepping jicofo's relay XML assembly against this parser. resolved: the TODO set is enumerated in the handler record (relay feedback sources, Colibri2ConferenceHandler.kt:526); stock jicofo's toEndpoint sends none of them (Extensions.kt:98-132) — the port keeps parse-tolerant handling and pins with the colibri2 fixtures
