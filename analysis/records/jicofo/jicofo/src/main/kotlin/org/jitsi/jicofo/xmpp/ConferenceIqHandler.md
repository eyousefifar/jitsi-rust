---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt
lang: kt
loc: 351
kind: source
priority: 0
target: focus
subsystem: control.client-protocol
status: done
decision: port
risk: medium
requirements: [R-fc-003]
touchpoints: ["<conference> (http://jitsi.org/protocol/focus)"]
rust_crates: [tokio, quick-xml, tracing]
perf_items: 1
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt"]
fixtures_needed: ["focus-iq/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/XMPPDomainAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/JitsiMeetConfig.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AuthenticationAuthority.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceRequest.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ktor/Application.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/visitors/VisitorsConfig.kt]]"

---
## Purpose

Handles the client `conference` IQ set (`http://jitsi.org/protocol/focus`), the join entry point of docs/03-control-plane.md#3 steps 2 to 4. It validates the room, applies authentication, decides visitor-queue redirection, gets or creates the conference through `FocusManager` (blocking MUC join), and answers with `ready`, `focusJid`, properties, and optionally `vnode`.

## In the system

Registered on the client XMPP connection as an `AbstractIqRequestHandler` for `ConferenceIq` element/namespace, IQ type set, mode sync (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:55-60). Constructed once by jicofo's service wiring. It delegates conference creation to [jicofo:.../FocusManager.kt] (`conferenceRequest`, FocusManager.kt:90-117), room filtering to [jicofo:.../ConferenceRoomFilter.kt], visitor redirection to [jicofo:.../JitsiMeetConferenceImpl.java] (`redirectVisitor`), and JWT claim reading to `JitsiToken.parseWithoutValidation` (focus verifies no signatures; docs/03-control-plane.md#2.1 fact 4). It also listens for component discovery to find the breakout-rooms domain.

## Behavior notes

1. `handleIQRequest` rejects unexpected IQ types with `internal_server_error` (jicofo:.../ConferenceIqHandler.kt:277-285). It rewrites `from` through the client proxy (`parseJidFromClientProxyJid`, [jicofo:.../Util.kt]:37 — the `focus.<domain>` component path of docs/03-control-plane.md#2.2), then processes on the IO pool and always sends a response, even on exception; the response goes to the original (proxy) JID (lines 287-311).
2. Although registered in `Mode.sync`, the handler returns `null` and replies manually from the pool; Smack never auto-answers (lines 58-59, 291-311).
3. Missing `room` attribute returns `bad_request` "No 'room' specified." (lines 98-101). A room rejected by `ConferenceRoomFilter` returns `bad_request` "Room not allowed: <reason>." and counts a dedicated metric (lines 130-139).
4. The JWT is parsed without validation; only `context.user.id` and `context.group` claims are extracted for visitor decisions (lines 102-104, 346-351). Signature checks happen at XMPP login (docs/03 fact 4).
5. The response carries `focusJid` plus properties: `authentication` (+`externalAuth`) when an auth authority exists, `sipGatewayEnabled` when jigasi is enabled (lines 106-124).
6. Authentication extension processing (`processExtensions`, lines 244-275): breakout rooms skip focus-side authentication (the prosody breakout module handles it); a new room requires an authenticated identity, except when all members have moved to breakout rooms (`hasBreakoutRooms`); failures return the authority's error IQ or `not authorized user domain`.
7. Visitor queue fast path: when the client advertises `visitors-version`, requests `visitor=true`, live-room mode is enabled, and the room is not yet live, the handler answers `ready=false` with property `live=false` and never creates a conference (lines 155-167). A second queue path after the MUC join handles non-allowed users the same way (lines 201-206).
8. `FocusManager.conferenceRequest` runs synchronously here — the MUC join happens inside the IQ handling. `RoomExistsException` maps to `conflict` "The room is in use."; any other exception maps to `internal_server_error` "Failed to start the conference." (lines 169-187).
9. `ready` in the result means `conference.isStarted && chatRoom.isJoined` (line 188). Room creation may also be requested through the REST mirror (docs/03 R-fc-010), which shares `FocusManager`.
10. After join, the handler publishes `visitors-supported` and computes `allowedInMainRoom`/`preferredInMainRoom` from room metadata; a vnode redirect happens when the client supports visitors and either requested it or is not preferred in the main room (lines 191-216).
11. On redirect, `vnode` is set and `focusJid` is replaced with the visitor node's focus JID from config; a missing node config logs an error and leaves the main-room focus JID (lines 221-229).
12. Component discovery updates `ConferenceRoomFilter.breakoutAddress` from the `breakout_rooms` component; absent component logs and clears it (lines 314-324).
13. Every request runs under an OpenTelemetry span `xmpp.conference` with `client.id` and `room.id` (lines 80-95). Three metrics count total, new, and rejected requests (lines 326-339).

## Rust design

A `conference_iq_handler` async task in `crates/focus`, registered on the client XMPP connection's IQ router (docs/07 section 3: `quick-xml` parse into `crates/protocol` `ConferenceIq` types). The proxy-JID rewrite becomes a pure function on the connection config. The blocking MUC join becomes `await` on `FocusManager::conference_request`, so the join storm path needs no thread pool; keep an explicit catch-all that always answers (fact 1) because clients hold a pending IQ. Error mapping stays a table: missing room → `bad_request`, filter rejection → `bad_request`, `RoomExists` → `conflict`, other failures → `internal_server_error` (facts 3, 8). Visitor-queue logic ports as pure predicates over the parsed properties map plus room state, shared with the REST mirror so both entrances behave identically.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Async join instead of one IO-pool thread parked per conference request | Bounded task count during join storms; no thread pinned per pending MUC join | low | Checklist item 3: docs/10 gate M5 targets 500 joins/s; upstream holds a pool thread per in-flight request |

Packet-path techniques do not apply (control plane). The visitor-queue fast path (fact 7) is already the storm protector; keep it synchronous and cheap.

## Tests and fixtures

Port `ConferenceIqHandlerTest.kt`; it covers room filtering, authentication rejection, ready semantics, and visitor redirection. Fixture `focus-iq/`: a `conference` IQ set with properties (including `visitor=true`, `visitors-version`), its result with `ready`/`focusJid`/properties, and the error variants (`bad_request` no-room, `bad_request` room-not-allowed, `conflict`, `not-authorized`, `internal_server_error`).

## Open questions

1. The full set of `ConferenceIq` properties read here versus properties forwarded verbatim into conference config (`rtcstatsEnabled` is read at line 144; others pass through `propertiesMap`). Resolve against the `ConferenceIq` protocol record in `jitsi-xmpp-extensions`. resolved: only rtcstatsEnabled is read explicitly (ConferenceIqHandler.kt:144, default 'true'); everything else forwards verbatim via propertiesMap (:171)
2. Behavior when `visitorsManager.enabled` is true but the room lacks visitor metadata entirely (only the `requireMucConfigFlag` branch is explicit, lines 192-193). Resolve when porting `VisitorsManager`. resolved: behavior pinned by the code: visitorsSupported = enabled && (chatRoom.visitorsEnabled == true || !requireMucConfigFlag) (ConferenceIqHandler.kt:191-197); missing metadata makes visitorsEnabled null, which falls to the requireMucConfigFlag branch
