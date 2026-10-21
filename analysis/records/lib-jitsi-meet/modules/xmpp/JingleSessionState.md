---
id: lib-jitsi-meet:modules/xmpp/JingleSessionState.ts
repo: lib-jitsi-meet
path: modules/xmpp/JingleSessionState.ts
lang: ts
loc: 25
kind: source
priority: 0
target: client
subsystem: client.jingle
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["jingle session-initiate", "jingle session-accept", "jingle session-terminate"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/JingleSession.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionState.spec.ts]]"
---

## Purpose

Three-value enum for the XEP-0166 session state: `PENDING`, `ACTIVE`, `ENDED` (lib-jitsi-meet:modules/xmpp/JingleSessionState.ts:1-20).

## In the system

`JingleSession` holds `this.state` and initializes it to `PENDING` (lib-jitsi-meet:modules/xmpp/JingleSession.ts, state default unverified in this pass). `JingleSessionPC` sets `ACTIVE` after the first offer/answer (JingleSessionPC.ts:1743-1744, 2896-2897), `ENDED` in `close()` (JingleSessionPC.ts:2152), and gates work on `_assertNotEnded` (JingleSessionPC.ts:662-664). `strophe.jingle.js` calls `onTerminated` on `session-terminate` (strophe.jingle.js:359-362).

## Behavior notes

1. `ACTIVE = 'active'`, `ENDED = 'ended'`, `PENDING = 'pending'`; values are the lowercase XEP-0166 names (lib-jitsi-meet:modules/xmpp/JingleSessionState.ts:7-19).
2. The file re-exports the three values as bare constants for backward compatibility (JingleSessionState.ts:22-25).
3. Transition points are owned by `JingleSessionPC`, not by the enum: PENDING to ACTIVE on first O/A (JingleSessionPC.ts:1743-1744, 2896-2897), any state to ENDED only in `close()` (JingleSessionPC.ts:2152). There is no ACTIVE-to-PENDING path.
4. `terminate` is a no-op when already ENDED (JingleSessionPC.ts:3098-3100); queued Jingle errors with reason `item-not-found` are swallowed in ENDED (JingleSessionPC.ts:1523).

## Rust design

One three-variant enum `JingleSessionState { Pending, Active, Ended }` on the session struct. No crate needed. Transitions are private to the session task, mirroring fact 3.

## Performance opportunities

None applies: a 25-line enum has no data path, no allocation, no I/O (docs/10-performance-playbook.md#5 items 1-6 are all vacuous here).

## Tests and fixtures

`JingleSessionState.spec.ts` exists upstream (lib-jitsi-meet:modules/xmpp/JingleSessionState.spec.ts); it asserts the enum values. No fixture needed. The transitions of facts 3-4 are covered by the `jingle/` fixtures of the JingleSessionPC record.

## Open questions

none.
