---
id: lib-jitsi-meet:modules/xmpp/moderator.js
repo: lib-jitsi-meet
path: modules/xmpp/moderator.js
lang: js
loc: 689
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: high
requirements: [R-fc-003, R-xs-020, R-xs-025]
touchpoints: ["conference@http://jitsi.org/protocol/focus", "logout@http://jitsi.org/protocol/focus", "reservation-error", "session-invalid"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/conference-iq.xml", "focus-iq/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/Lobby.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LoginUrlIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SessionInvalidPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ReservationErrorPacketExt.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_client_proxy.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_reservations.lua]]"

  - "[[lib-jitsi-meet:modules/xmpp/moderator.spec.js]]"
---
## Purpose

`Moderator` is the client half of the focus-allocation round trip. It builds the conference request, sends it as a `conference` IQ set to the focus JID (or as an HTTP POST to `conferenceRequestUrl`), parses the reply into `ready`/`focusJid`/`sessionId`/properties, and retries with exponential backoff until jicofo admits the room. It also owns the session-id lifecycle (`authenticate`, `logout`) (lib-jitsi-meet:modules/xmpp/moderator.js:57-92, 301-379).

This is a behavior reference for the jicofo `ConferenceIqHandler` port in `crates/focus`, not a port target.

## In the system

xmpp.ts constructs exactly one `Moderator` per connection (lib-jitsi-meet:modules/xmpp/xmpp.ts:357) and exposes it to the app. The IQ payload matches [jitsi-xmpp-extensions:.../ConferenceIq.java]; the server peer is [jicofo:.../ConferenceIqHandler.kt], which answers `ready`, `focusjid`, `session-id`, `vnode`, and `<property>` children. `isFocusJid` feeds the JVB-offer origin check in JitsiConference (lib-jitsi-meet:JitsiConference.ts:4318-4331). Lobby client logic lives in [lib-jitsi-meet:modules/xmpp/Lobby.js], not here; `xmpp.lobbySupported` (xmpp.ts:288, 663) comes from disco, and lobby access approval uses its own IQs (Lobby.js:509). `jitsiAccess` does not appear in this file — lobby gating on the wire is XEP-0045 + the 407 `<lobbyroom>` error, recorded under [R-xs-020].

## Behavior notes

1. Target JID is `options.hosts.focus`, defaulting to `focus.<domain>`; mode is `http` when `conferenceRequestUrl` is set, else `xmpp` (moderator.js:80-92).
2. `focusUserJids` is seeded from `options.focusUserJid` and grows with every response's `focusjid` (moderator.js:94-100, 393-398). `isFocusJid` matches a full JID whose bare part starts with a known `focusJid/` (moderator.js:129-142).
3. Request content: `room`, `machine-uid` (Settings.machineId), optional `session-id`, optional `token` attribute from the connection URL, and properties `startAudioMuted`, `startVideoMuted`, `rtcstatsEnabled=false` only when rtcstats is off, `visitors-version=1` and optional `visitor=true` unless the client is jibri/SIP (moderator.js:170-214).
4. IQ shape: `iq type='set' to=<focus jid>` with `<conference xmlns='http://jitsi.org/protocol/focus' machine-uid room token [session-id]>` and one `<property name value/>` per property (moderator.js:221-253).
5. Response parse reads attributes `focusjid`, `session-id`, `identity`, `ready` (`'true'`), `vnode`, and properties `authentication`, `externalAuth`, `sipGatewayEnabled` (true), `live` (`'false'` only on explicit false) (moderator.js:261-291).
6. `sendConferenceRequest` never rejects on transient failures: it loops internally with an exponential backoff of 1 s * 2^n capped at 120 s, reset on success or not-live (moderator.js:33-52, 415-431, 455-464). In XMPP mode it calls `connection.flush()` right after `sendIQ` to avoid Strophe's send queue latency (moderator.js:316-325).
7. Success path: stores `sessionId` in Settings, emits `IDENTITY_UPDATED`, sets `sipGatewayEnabled`; `live=false` emits `CONNECTION_FAILED` with `NOT_LIVE_ERROR` (moderator.js:389-425). `ready=true` with a `vnode` and non-jibri client emits `CONNECTION_REDIRECTED(vnode, focusJid)` — skipped when the client is moving out of a breakout room to the main room (moderator.js:429-451).
8. IQ error classification (moderator.js:541-592): `reservation-error` child -> `RESERVATION_ERROR(error-code, text)` and stop [R-xs-025]; `<resource-constraint>` element or text (the mod_time_restricted refusal, relayed by jicofo) -> `TIME_LIMIT_ERROR`, no retry (moderator.js:19-27, 478-484, 578-583); `session-invalid` or `not-acceptable` -> drop the saved session-id and retry while the error backoff is under 60 s (moderator.js:498-501, 515-521); `not-authorized` -> emit `AUTHENTICATION_REQUIRED` and stop (moderator.js:504-511); anything else -> retry until backoff, then `CONNECTION_FAILED` with `CONFERENCE_REQUEST_FAILED` (moderator.js:522-529). All errors go through `handleStropheError` for logging/analytics (moderator.js:543-549).
9. The HTTP path classifies the same errors from a plain-text body: `resource-constraint` substring, `400 invalid-session`, and HTTP 403 map to the same handlers (moderator.js:336-371).
10. `authenticate(roomJid)` sends the same conference IQ and saves the returned `session-id`; the reject value carries the first error child's tag name and the error text (moderator.js:616-650). `logout` sends `<logout session-id xmlns='http://jitsi.org/protocol/focus'/>` and clears the stored session-id on success; it no-ops without a session (moderator.js:656-688).
11. `sendConferenceRequest` is one-shot per connection: a `conferenceRequestSent` flag makes later calls resolve immediately, which also prevents visitors from looping (moderator.js:301-310, 373-378).

## Rust design

No port. This record pins the client-visible contract for `crates/focus`:

1. The `crates/focus` `ConferenceIqHandler` port must produce exactly the attribute set of facts 4-5 and the error conditions of fact 8; the client's retry ladder and event mapping depend on each condition verbatim. Port jicofo's tests ([jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt]) plus wire fixtures.
2. `vnode` redirect semantics: the client follows `CONNECTION_REDIRECTED` and reconnects to the visitor queue unless it is leaving a breakout room (fact 7). The visitor feature is jicofo's `VisitorsManager` decision (ConferenceIqHandler.kt:208-227).
3. The `logout`/`authenticate` session-id flow is JWT-to-session-id binding: the focus returns `session-id` for authenticated users and clients present it back (fact 10). The `crates/focus` session store must key on it.
4. `conferenceRequestSent` (fact 11) means a server must tolerate a client that never re-requests after a redirect; the flag resets only via a new XmppConnection.

## Performance opportunities

None applies. One IQ per join, one retry loop bounded by exponential backoff; no per-message or per-packet path. The only recurring traffic is the retry while `ready=false` (a conference that never becomes live), capped at 120 s intervals (fact 6).

## Tests and fixtures

Upstream reference test: `modules/xmpp/moderator.spec.js` (verified: reference/lib-jitsi-meet/modules/xmpp/moderator.spec.js). Fixtures before the focus port passes: a conference IQ set from a stock client (replay `xmpp/conference-iq.xml`); a `ready=true` result with `focusjid`/`session-id`/properties; an error IQ each for `not-authorized`, `session-invalid`, `not-acceptable`, `reservation-error`, and `resource-constraint`; a `ready=false` result (drives the retry ladder); and an HTTP POST/JSON pair with `Authorization: Bearer` for the `conferenceRequestUrl` path. Store under `xmpp/` and `focus-iq/`.

## Open questions

1. Which jicofo release added `rtcstatsEnabled` and `visitors-version` properties, and does `crates/focus` need feature detection when a stock older client omits them? Resolve by reading `reference/jicofo` ConferenceIq handler property handling once the visitors record lands.
2. The reservation system error shape (`reservation-error` with `error-code`) is produced by the Prosody `mod_reservation` plugin, not jicofo (fact 8). The `crates/xmpp` reservation component (R-xs-025) must own that error; resolve with the prosody-plugins records.
