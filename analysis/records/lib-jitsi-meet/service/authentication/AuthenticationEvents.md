---
id: lib-jitsi-meet:service/authentication/AuthenticationEvents.ts
repo: lib-jitsi-meet
path: service/authentication/AuthenticationEvents.ts
lang: ts
loc: 11
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/authentication/AuthenticationEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
---
## Purpose

String enum of the single authentication event name the conference emits.

## In the system

Consumed by `JitsiConferenceEventManager`, `modules/xmpp/moderator.js`, and `modules/xmpp/ChatRoom.ts` (grep over the clone). Pure data.

## Behavior notes

1. One value only: `IDENTITY_UPDATED = 'authentication.identity_updated'` (lib-jitsi-meet:service/authentication/AuthenticationEvents.ts:10).
2. The JSDoc fixes the payload: `(authenticationEnabled, userIdentity)` where a null identity means logged out (lib-jitsi-meet:service/authentication/AuthenticationEvents.ts:3-9).

## Rust design

Behavior reference. No Rust port. Event names stay in the TS client; a Rust headless client would mirror the string only.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/authentication/AuthenticationEvents.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
