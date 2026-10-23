---
id: lib-jitsi-meet:modules/connectivity/IceFailedHandling.spec.ts
repo: lib-jitsi-meet
path: modules/connectivity/IceFailedHandling.spec.ts
lang: ts
loc: 95
kind: test
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/connectivity/IceFailedHandling.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts]]"
  - "[[lib-jitsi-meet:modules/util/Listenable.ts]]"
---
## Purpose

Tests the ICE-failure recovery flow: ping wait, timeout, then JVB session restart request.

## In the system

Karma unit test with a mocked conference and mocked XMPP ping. The Jasmine clock drives the 2.5 s timeout (lib-jitsi-meet:modules/connectivity/IceFailedHandling.spec.ts:34-93).

## Behavior notes

1. When the Jingle session supports restarts, `start()` waits for the ping, then the ICE timeout, then calls `_stopJvbSession` with `{ reason: 'connectivity-error', reasonDescription: 'ICE FAILED', requestRestart: true, sendSessionTerminate: true }` (lib-jitsi-meet:modules/connectivity/IceFailedHandling.spec.ts:65-79).
2. `cancel()` before the timeout prevents the terminate call entirely (lib-jitsi-meet:modules/connectivity/IceFailedHandling.spec.ts:80-93).

## Rust design

Port as a two-stage timer (ping deadline, then ice-timeout) with a cancel token, in the client Rust core. `requestRestart: true` maps to the jicofo-visible session-terminate/restart request, so the emitted options are wire-adjacent behavior to preserve.

## Performance opportunities

None applies. Two timers per ICE failure, not a per-packet path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port both cases to the client Rust core connectivity module. Fixture: none beyond the options object.

## Open questions

none.
