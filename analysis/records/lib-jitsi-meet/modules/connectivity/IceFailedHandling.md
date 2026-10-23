---
id: lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts
repo: lib-jitsi-meet
path: modules/connectivity/IceFailedHandling.ts
lang: ts
loc: 95
kind: source
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["jingle session-terminate", "conference@jitsi.org/protocol/focus"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.ping.ts]]"
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
---
## Purpose

`IceFailedHandling` decides when a failed JVB ICE session becomes a `session-terminate` restart request to jicofo. Jicofo then re-invites the participant with a fresh media session, minimizing disruption (lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts:9-15).

## In the system

Created and driven by `JitsiConference` on ICE failure. It has exactly three operations: `start`, `cancel`, and the private `_actOnIceFailed`.

## Behavior notes

1. `start()` pings the XMPP server with a 65 s timeout: ping success implies internet is back; the comment notes that after 65 s of silence a XMPP resume attempt would fail unrecoverably with `item-not-found` from the server (lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts:63-73).
2. On ping success, a further 2 s timer gives ICE a chance to recover from FAILED to CONNECTED before acting (lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts:73-80).
3. The action: if a JVB jingle session exists and its ICE state is not `connected`, the client sends the `JVB_ICE_RESTARTED` stats entry and stops the session with reason `connectivity-error` / `ICE FAILED`, `requestRestart: true`, and a real `session-terminate` (lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts:47-56). Jicofo answers the restart by re-inviting.
4. No JVB session, or ICE recovered, or a ping error, all result in no action (lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts:43-48, 82-84). `cancel()` flips the canceled flag and clears the timer (lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts:91-94).

## Rust design

No port. Client behavior reference for the `focus` crate: the client-driven restart loop means jicofo must accept `session-terminate` with `reason=connectivity-error` plus a session restart request and re-invite into the same room. The 65 s + 2 s timing is the de-facto recovery budget a Rust client harness should reproduce.

## Performance opportunities

None applies. One-shot recovery task with two timers; no data path (docs/10-performance-playbook.md#5 items 1-6).

## Tests and fixtures

Upstream reference test: `IceFailedHandling.spec.ts` (lib-jitsi-meet:modules/connectivity/IceFailedHandling.spec.ts, other agent's batch). Fixture: none required; the timers are the content.

## Open questions

none
