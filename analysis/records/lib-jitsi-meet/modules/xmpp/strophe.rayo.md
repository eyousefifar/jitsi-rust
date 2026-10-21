---
id: lib-jitsi-meet:modules/xmpp/strophe.rayo.ts
repo: lib-jitsi-meet
path: modules/xmpp/strophe.rayo.ts
lang: ts
loc: 156
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: low
requirements: [R-xs-023]
touchpoints: ["rayo dial/hangup (urn:xmpp:rayo:1)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/rayo-dial.xml"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ConnectionPlugin.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua]]"
---

## Purpose

Rayo client plugin for SIP dial-out. It sends `<dial>` IQ sets with `JvbRoomName` (and optional `JvbRoomPassword`) headers to the focus MUC JID, remembers the returned call resource, and hangs up with `<hangup>` addressed to that resource (lib-jitsi-meet:modules/xmpp/strophe.rayo.ts:54-155).

## In the system

Attached as the optional `rayo` connection plugin (lib-jitsi-meet:modules/xmpp/XmppConnection.ts:140). xmpp.ts forwards the public dial API to it (xmpp.ts:1265) and `ChatRoom.dial` supplies the number and the room name/password (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2448-2449). The server-side Rayo call-control component is jigasi (`reference/jigasi/src/main/java/org/jitsi/jigasi/xmpp/CallControl.java`, unverified handler wiring); jicofo only declares the client feature namespace `urn:xmpp:rayo:client:1` in its disco features (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt:63).

## Behavior notes

1. `init` registers a handler for `iq type='set'` in `urn:xmpp:rayo:1`; `onRayo` only logs and returns `undefined`, which removes the handler after the first incoming Rayo IQ (strophe.rayo.ts:26-42).
2. `dial` rejects immediately without a `focusMucJid` (strophe.rayo.ts:61-66).
3. The dial IQ is `type='set' to=<focus MUC jid>` with `<dial from to xmlns='urn:xmpp:rayo:1'>`, a `<header name='JvbRoomName' value=...>` child, and a second `JvbRoomPassword` header only when a password is set (strophe.rayo.ts:67-87).
4. The result's `<ref uri>` attribute is the call resource; the leading `xmpp:` scheme is stripped and kept in `callResource` (strophe.rayo.ts:94-97).
5. `hangup` sends `iq type='set' to=<callResource>` with `<hangup xmlns='urn:xmpp:rayo:1'/>` and clears `callResource` on both success and error; without a call in progress it rejects with `'No call in progress'` (strophe.rayo.ts:119-155).
6. Errors pass through `handleStropheError` for centralized logging/analytics (strophe.rayo.ts:101-108, 145-151).

## Rust design

No port. This pins the SIP dial-out contract for the `crates/sip` gateway (jigasi port):

1. The dial entry point is the focus MUC JID with Rayo headers `JvbRoomName`/`JvbRoomPassword` (fact 3); the `crates/xmpp` routing must deliver `urn:xmpp:rayo:1` IQ sets addressed to the room to the gateway component, and the gateway must answer with `<ref uri='xmpp:...'>` (fact 4).
2. `hangup` targets the call resource JID directly (fact 5), so the gateway must keep per-call JIDs routable for the call's lifetime.
3. The one-shot incoming handler (fact 1) means clients ignore inbound Rayo control after the first IQ; the gateway must not rely on client-side Rayo events.

## Performance opportunities

None applies. One IQ per dial and one per hangup; no recurring traffic.

## Tests and fixtures

Upstream reference tests: none found (unverified). Fixture: a `<dial>` IQ with room name and password headers, its `<ref>` result, and a `<hangup>` IQ pair, stored as `xmpp/rayo-dial.xml`, for `crates/sip` conformance.

## Open questions

1. Which jigasi class terminates `urn:xmpp:rayo:1` dial IQs addressed to the MUC room (component vs MUC-hosted)? Resolve with a second pass over `reference/jigasi` `CallControl.java` when the sip records are written.
