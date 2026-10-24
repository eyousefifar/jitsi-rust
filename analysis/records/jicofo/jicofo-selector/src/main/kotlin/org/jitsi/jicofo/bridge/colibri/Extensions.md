---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt
lang: kt
loc: 149
kind: source
priority: 0
target: focus
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["conference-modified@jitsi:colibri2", "endpoint@jitsi:colibri2", "sources@jitsi:colibri2"]
rust_crates: [tokio, quick-xml]
perf_items: 1
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt"
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranscriptionTest.kt"
fixtures_needed: ["colibri2/conference-modified-response"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ParticipantInfo.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/ConferenceModifiedIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Colibri2Endpoint.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Capability.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/MediaSource.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sources.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StatsId.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/SsrcGroup.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
---
## Purpose

Helper layer between the manager/session and the wire: response parsing (`parseTransport`, `parseSources`), endpoint and source serialization (`toEndpoint`, `toColibriMediaSources`), and the async IQ send helper `sendIqAndHandleResponseAsync`. Cited as a collaborator by [[jicofo:.../Colibri2Session.kt]].

## In the system

`parseSources` and `parseTransport` are called by the manager in `handleResponse` (jicofo:.../ColibriV2SessionManager.kt:826-830). `toEndpoint` and `toColibriMediaSources` are called by the session for endpoint create/update and relay media (Colibri2Session.kt:139, 191, 630, 647, 689). `sendIqAndHandleResponseAsync` is the transport for all non-allocation session requests (Colibri2Session.kt:445, 545). Wire shapes follow docs/04-protocol-reference.md section 4 (`<endpoint>`, `<transport>`, `<sources>`).

## Behavior notes

1. `parseTransport` returns the `Transport` of the endpoint with the given id, or null (jicofo:.../Extensions.kt:35-37). `parseSources` reads conference-level feedback sources and adds them under the owner constant `SSRC_OWNER_JVB` ("jvb"), with msid `mixedmslabel mixedlabel{type}0` — the format jitsi-meet clients expect for bridge sources (jicofo:.../Extensions.kt:39-58, 145-149). Matches docs/02-media-plane.md#8 item 7.
2. `toColibriMediaSources` groups an `EndpointSourceSet` into `MediaSource`s keyed by source name; unnamed sources fall back to `Source.nameForIdAndMediaType(endpointId, mediaType, 0)` (the `endpointId-v0` form) for single-source client compatibility; the `synthetic` flag is preserved so the bridge forwards synthetic sources only to subscribed endpoints; an `SsrcGroup` whose SSRCs have no `Source` throws `IllegalStateException` (jicofo:.../Extensions.kt:60-96).
3. `toEndpoint` sets id, and on `create` also `statsId` plus capabilities: `CAP_SOURCE_NAME_SUPPORT` always, private-address, SSRC-rewriting, RTP-MID-demux, and `diarize` conditionally from the participant flags; `sources` are included on every non-expire request (upstream TODO notes the redundancy); `expire` sets the expire flag (jicofo:.../Extensions.kt:98-132).
4. `sendIqAndHandleResponseAsync` sends the IQ with a `StanzaCollector`, submits the blocking `nextResult()` to the shared ioPool, and always cancels the collector in `finally` (jicofo:.../Extensions.kt:134-143). Its out-of-order response consequence is documented in [[jicofo:.../Colibri2Session.kt]] fact 10.

## Rust design

Free functions become an `xml` helper module in `crates/focus`, working on `crates/protocol` colibri2 types: `parse_transport`, `parse_sources` (owner `"jvb"`, msid template preserved), and `ParticipantInfo::to_endpoint`. Keep fact 2's fallback naming and the synthetic-source flag exactly; both are wire-visible. Keep fact 3's "sources on every non-expire endpoint" behavior for compatibility, with a comment. `sendIqAndHandleResponseAsync` disappears: `Connection::send_iq` returns a future resolving to the response, and the session's per-session ordered task provides the ordering the ioPool could not; that replacement is counted in the session record ([[jicofo:.../Colibri2Session.kt]]), not in the table below.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Decode `conference-modified` responses with a typed reader instead of building a full element tree per response | Fewer per-response allocations on every allocation and update | low | docs/10 section 5 item 1: response parsing runs once per control message; gate M5 join storms multiply it |

## Tests and fixtures

Behavior is asserted by `ColibriV2SessionManagerTest` (transport/source parsing) and `ColibriTranscriptionTest` (endpoint XML). Fixture `colibri2/conference-modified-response`: one success response carrying feedback sources (`jvb-a0`/`jvb-v0`), one endpoint transport, and sources with an FID group and an unnamed source (exercises the fallback id of fact 2).

## Open questions

1. Whether any stock client still relies on the unnamed-source fallback id (`endpointId-v0`); the port must keep it either way (fact 3), but the answer decides whether a fixture without source names is required. Resolve against lib-jitsi-meet source signaling. Currently unverified. resolved: keep the unnamed-source fallback (fact 3) and require the no-source-name fixture for the fallback path — covered by the colibri2/ fixture set
