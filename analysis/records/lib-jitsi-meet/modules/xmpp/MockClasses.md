---
id: lib-jitsi-meet:modules/xmpp/MockClasses.ts
repo: lib-jitsi-meet
path: modules/xmpp/MockClasses.ts
lang: ts
loc: 96
kind: source
priority: 0
target: client
subsystem: client.xmpp
status: done
decision: reference
risk: low
requirements: [R-cl-002]
touchpoints: ["XMPP connection lifecycle"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/MockClasses.ts]]"
---

## Purpose

Test doubles for the XMPP layer: `MockChatRoom` (a `Listenable` no-op) and `MockStropheConnection` (a scriptable stand-in for `Strophe.Connection`) (lib-jitsi-meet:modules/xmpp/MockClasses.ts:10-95).

## In the system

`MockStropheConnection` is injected into `XmppConnection` by specs (`XmppConnection.spec.ts`) in place of the real Strophe connection; `sentIQs` is the inspection surface (MockClasses.ts:29, 84-87). `MockChatRoom` satisfies the `addPresenceListener` contract used by `SignalingLayerImpl`. Not shipped: production code does not import this file (grep over reference/lib-jitsi-meet shows only specs and `modules/qualitycontrol/MockClasses.ts`, a separate file).

## Behavior notes

1. `MockStropheConnection.connect` stores the status callback and fires nothing until `simulateConnectionState` is called (MockClasses.ts:54-56, 72-79).
2. `simulateConnectionState(CONNECTED)` fakes an open WebSocket via `_proto.socket.readyState`; every other state clears it, then the callback fires (MockClasses.ts:72-79).
3. `sendIQ` records the IQ and synchronously invokes the result callback, so specs assert on `sentIQs` (MockClasses.ts:84-87).
4. `disconnect` replays DISCONNECTING then DISCONNECTED (MockClasses.ts:61-64). `service` is a fixed `wss://localhost/xmpp-websocket` (MockClasses.ts:47-49).
5. `MockChatRoom` implements only `addPresenceListener` as a no-op (MockClasses.ts:14-16).

## Rust design

No port; `decision: reference` because the shapes are the useful part. Our Rust test doubles should expose the same three control points: scripted status transitions, a recorded IQ log, and synchronous acks. This mirrors how `crates/xmpp` tests will fake the client without a real socket (docs/08-file-analysis-system.md#7 fixture strategy).

## Performance opportunities

None applies: test scaffolding, never on a data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

This file is itself test infrastructure. No tests to port, no fixtures. Consumers: `XmppConnection.spec.ts`, `xmpp.spec.ts` (existence unverified beyond the file list in reference/lib-jitsi-meet/modules/xmpp/).

## Open questions

none.
