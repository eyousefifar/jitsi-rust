---
id: lib-jitsi-meet:modules/xmpp/ResumeTask.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/ResumeTask.spec.ts
lang: ts
loc: 144
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: [stream-management]
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/ResumeTask.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/ResumeTask.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
---
## Purpose

Tests the XMPP stream-resume retry scheduler: scheduling against online/offline events, cancellation, and the exponential retry delay bounds.

## In the system

Karma unit test with mocked `setTimeout`/online-offline events (lib-jitsi-meet:modules/xmpp/ResumeTask.spec.ts:43-143).

## Behavior notes

1. The retry task schedules immediately when online and waits for the online event when offline; cancel prevents execution; an offline/online cycle reschedules (lib-jitsi-meet:modules/xmpp/ResumeTask.spec.ts:61-108).
2. The retry delay is random in a range that triples each attempt: 1-3 s first, 3-9 s second, 4.5-27 s third (delay *= 1.5 per attempt), and an offline/online cycle does not increase the delay (lib-jitsi-meet:modules/xmpp/ResumeTask.spec.ts:110-140).

## Rust design

Port as a tokio task with a randomized exponential delay and an offline gate. The delay bounds matter to reconnect storms the XMPP server sees (M5 gate, docs/10 section 6); keep them exact in the client core.

## Performance opportunities

None applies. One timer per resume attempt (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the schedule/cancel/reschedule cases and the delay-range table to the client Rust core connection module.

## Open questions

none.
