---
id: lib-jitsi-meet:modules/xmpp/strophe.ping.ts
repo: lib-jitsi-meet
path: modules/xmpp/strophe.ping.ts
lang: ts
loc: 225
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: adapt
risk: medium
requirements: [R-xs-006, R-cl-002]
touchpoints: ["XEP-0199 ping (urn:xmpp:ping)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/ping.xml"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ConnectionPlugin.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheLastSuccess.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts]]"
---
## Purpose

XEP-0199 client plugin. It pings a configurable JID on an interval, skips pings when other server traffic proves liveness, and escalates consecutive failures to a callback that `XmppConnection` turns into a forced WebSocket close and resume (lib-jitsi-meet:modules/xmpp/strophe.ping.ts:42-79; XmppConnection.ts:776-781).

## In the system

`XmppConnection` constructs it in the constructor with `getTimeSinceLastServerResponse` wired to `LastSuccessTracker` (raw stanza input) and `onPingThresholdExceeded` wired to `_onPingErrorThresholdExceeded` (lib-jitsi-meet:modules/xmpp/XmppConnection.ts:233-239, 212-213). `startInterval` runs while connected and `stopInterval` on DISCONNECTED (XmppConnection.ts:449, 451). The ping target domain is `xmppPing.domain || connection.domain` (XmppConnection.ts:334-336). xmpp.ts reads `getPingSuspendTime` for connection-dropped analytics (xmpp.ts:364, 954).

## Behavior notes

1. Defaults: interval 10000 ms, timeout 5000 ms, threshold 2 failures; worst-case dead-peer detection is `threshold * interval + timeout` = 25 s (strophe.ping.ts:8-23).
2. `ping` records an execution timestamp, then sends `iq type='get'` with `<ping xmlns='urn:xmpp:ping'/>` through `sendIQ2`, so a ping sent during a disconnect is parked and re-sent after resume instead of failing (strophe.ping.ts:100-111; XmppConnection.ts:743-769).
3. Each interval tick first checks raw-input liveness: if the time since the last server response is smaller than the time since the last check, it skips the ping, resets `failedPings`, and only refreshes the execution timestamp (strophe.ping.ts:128-138).
4. On ping success it stores `_lastServerCheck = lastSuccess + now` to compensate for the gap between raw input and JS processing, and resets `failedPings` (strophe.ping.ts:140-147).
5. On ping error or timeout it increments `failedPings`; at threshold it logs an error and calls `_onPingThresholdExceeded` (strophe.ping.ts:147-157). Only the WebSocket path kills the socket; BOSH relies on Strophe's own request failures (XmppConnection.ts:776-781).
6. `pingExecIntervals` keeps `120000 / interval` (default 12) timestamps; `getPingSuspendTime` computes the max gap between them plus now, minus one interval, floored at 0 — the device-sleep detector (strophe.ping.ts:75-78, 178-224).

## Rust design

No port. Server contract for `crates/xmpp` [R-xs-006]:

1. The server must answer `iq type='get'` with `<ping xmlns='urn:xmpp:ping'/>` with a `result` for every bound session, including sessions that are mid-resume (fact 2 parks and replays pings after resume, so late answers must not error with `item-not-found`).
2. Detection timing the server must tolerate: a client declares the connection dead after up to 25 s of silence and then kills the socket (fact 1); server-side idle timeouts must exceed this or resumes will race.
3. Rust mirror for the headless test client: `PingPlugin { interval, timeout, threshold, last_server_rx: Instant }` with the skip rule of fact 3 to avoid self-inflicted pings when downlink traffic flows.

## Performance opportunities

None applies. One small IQ per 10 s at most, and usually zero because any downlink stanza suppresses it (fact 3). `getPingSuspendTime` is O(12) per call (strophe.ping.ts:195-224).

## Tests and fixtures

Upstream reference tests: none found for this file (unverified). Fixture: a `ping` get and its `result` over WebSocket, plus a no-response timeout trace, stored as `xmpp/ping.xml` for the `crates/xmpp` XEP-0199 conformance check.

## Open questions

none.
