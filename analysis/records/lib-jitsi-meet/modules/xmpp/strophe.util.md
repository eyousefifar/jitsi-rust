---
id: lib-jitsi-meet:modules/xmpp/strophe.util.ts
repo: lib-jitsi-meet
path: modules/xmpp/strophe.util.ts
lang: ts
loc: 128
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: drop
risk: low
requirements: [R-xs-001]
touchpoints: ["BOSH (XEP-0124)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
---

## Purpose

`initStropheUtil` replaces `Strophe.log` with a jitsi logger adapter and installs two Strophe helpers: `Strophe.getLastErrorStatus()` (the HTTP status of the last failed BOSH request, cleared on the next 200) and `Strophe.getStatusString()` (status enum to name) (lib-jitsi-meet:modules/xmpp/strophe.util.ts:47-128).

## In the system

xmpp.ts calls `initStropheUtil()` once during `initStropheNativePlugins` (lib-jitsi-meet:modules/xmpp/xmpp.ts:206-214). The two helpers are read in the connection-status handler: `getStatusString` for status logging (xmpp.ts:993) and `getLastErrorStatus` to classify why the connection died — BOSH HTTP 5xx means server-side, status 0 means network (xmpp.ts:1090-1100).

## Behavior notes

1. `lastErrorStatus` starts at -1 and is captured from Strophe WARN lines matching `request errored, status: (\d+), number of errors: \d+` (strophe.util.ts:25, 41-42, 74-81).
2. It resets to -1 when a DEBUG line matching `request id \d+.\d+ got 200` arrives, so one success clears a transient error (strophe.util.ts:34, 65-72).
3. A Strophe message about `timed out (secondary), restarting` is downgraded from ERROR to WARN because that request restarts and is not final (strophe.util.ts:56-61).
4. `getStatusString` covers BINDREQUIRED, ERROR, CONNECTING, CONNFAIL, AUTHENTICATING, AUTHFAIL, CONNECTED, DISCONNECTED, DISCONNECTING, ATTACHED, and returns `unknown` otherwise (strophe.util.ts:102-127).

## Rust design

Drop. This is a logging shim around Strophe internals in a client-only file; no Rust port. The server-side takeaway for `crates/xmpp` is behavioral: BOSH clients classify connection failures from the HTTP status of the failed poll (fact 1, xmpp.ts:1090-1100), so the BOSH endpoint must return accurate codes — 503 with a proper error for overload, 404 for a dead session — and must not fail a poll with a generic 200 body (docs/03-control-plane.md). [R-xs-001]

## Performance opportunities

None applies. Two regex tests per Strophe log line, all off the data path (strophe.util.ts:64-87).

## Tests and fixtures

None to port (decision `drop`). The BOSH status-code behavior is covered by the `crates/xmpp` BOSH fixture set, not by a port of this file.

## Open questions

none.
