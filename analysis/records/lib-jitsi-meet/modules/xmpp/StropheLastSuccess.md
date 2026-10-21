---
id: lib-jitsi-meet:modules/xmpp/StropheLastSuccess.ts
repo: lib-jitsi-meet
path: modules/xmpp/StropheLastSuccess.ts
lang: ts
loc: 66
kind: source
priority: 0
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["XMPP BOSH/WebSocket raw input", "analytics connectivity fields"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.ping.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.stream-management.ts]]"
---

## Purpose

`LastRequestTracker` wraps `Strophe.Connection.rawInput` to record the time of the last stanza received while connected and the last raw message containing `failure` (lib-jitsi-meet:modules/xmpp/StropheLastSuccess.ts:1-4).

## In the system

`XmppConnection` constructs and starts it against the strophe connection (lib-jitsi-meet:modules/xmpp/XmppConnection.ts:8; `startTracking` call site XmppConnection.ts:213 in this pass, one usage expected). Its two getters surface as `XmppConnection.getTimeSinceLastSuccess`/`getLastFailedMessage` (XmppConnection.ts:519-533), consumed by RTCStats heartbeat options (XmppConnection.ts:236), the connection analytics payload (xmpp.ts:365, 955), and the reconnect failure report (xmpp.ts:1113).

## Behavior notes

1. `startTracking` monkey-patches `rawInput`, keeping the original callback and forwarding all arguments (StropheLastSuccess.ts:28-44).
2. The success timestamp is updated only when `xmppConnection.connected` is true; this excludes `item-not-found` or other errors during a websocket reconnect from counting as liveness (StropheLastSuccess.ts:38-42).
3. A raw message containing the substring `failure` is stored verbatim as `_lastFailedMessage`; there is no parse and no dedup, so repeated failures overwrite (StropheLastSuccess.ts:33-35).
4. `getTimeSinceLastSuccess` returns null before the first success and otherwise `Date.now() - last` (StropheLastSuccess.ts:61-65).

## Rust design

No port. One `Instant` and one `Option<String>` behind the connection's receive path; the only subtle rule is fact 2, gate liveness updates on the connection being established. Server note: the client's heartbeat/alerting uses this value, so our server must send *something* (pings, acks) or clients will report growing `time_since_last_success` even while healthy XEP-0198 streams stay alive (docs/09-rustdesk-transport-lessons.md#3 keepalive asymmetry pattern).

## Performance opportunities

None applies: two field writes per received stanza and no allocations beyond the stored failure string (docs/10-performance-playbook.md#5 items 1-4).

## Tests and fixtures

No dedicated upstream spec exists (unverified; none in reference/lib-jitsi-meet/modules/xmpp/). Behavior is exercised through `XmppConnection.spec.ts`. No fixture needed; the reconnect report shape of fact in `xmpp.ts:1113` belongs to the XmppConnection record's fixtures.

## Open questions

none.
