---
id: lib-jitsi-meet:modules/xmpp/XmppConnection.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/XmppConnection.spec.ts
lang: ts
loc: 343
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: [XMPP over WebSocket]
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/XmppConnection.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ResumeTask.ts]]"
---
## Purpose

Tests `XmppConnection`: queued IQ sending across reconnections (`sendIQ2`) and the WebSocket keep-alive loop.

## In the system

Karma unit test with a mocked underlying connection and fetch (lib-jitsi-meet:modules/xmpp/XmppConnection.spec.ts:24-343).

## Behavior notes

1. `sendIQ2` sends immediately when connected, defers until reconnect, times out when the connection never arrives, and rejects on explicit disconnect (lib-jitsi-meet:modules/xmpp/XmppConnection.spec.ts:51-149).
2. The keep-alive sends the first request shortly after connect and keeps sending on interval even when a request fails, and it never logs the token in failures (lib-jitsi-meet:modules/xmpp/XmppConnection.spec.ts:150-227).
3. Keep-alive robustness: an unsettled request is aborted, a fetch that ignores the abort signal does not wedge the loop, disconnect stops the loop with a request in flight, and reconnect restarts it (lib-jitsi-meet:modules/xmpp/XmppConnection.spec.ts:228-343).

## Rust design

Port as a tokio interval task plus a one-shot map for pending IQs in the client Rust core connection module. The abort/ignore-abort cases define the required cancellation semantics.

## Performance opportunities

None applies. One timer and one request per keep-alive interval (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port all eight keep-alive cases and the four sendIQ2 cases to the client Rust core.

## Open questions

none.
