---
id: lib-jitsi-meet:JitsiConferenceEvents.spec.ts
repo: lib-jitsi-meet
path: JitsiConferenceEvents.spec.ts
lang: ts
loc: 107
kind: test
priority: 2
target: client
subsystem: client.conference
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["JitsiConferenceEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConferenceEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
---
## Purpose

Regression guard for the public string constants of `JitsiConferenceEvents`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `JitsiConferenceEvents.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins about 90 conference event strings. Examples: `CONFERENCE_FAILED = 'conference.failed'`, `DOMINANT_SPEAKER_CHANGED = 'conference.dominantSpeaker'`, `USER_JOINED = 'conference.userJoined'` (lib-jitsi-meet:JitsiConferenceEvents.spec.ts:14-100).
2. Two private events are pinned too: `_MEDIA_SESSION_STARTED = 'conference.media_session.started'` and `_MEDIA_SESSION_ACTIVE_CHANGED = 'conference.media_session.active_changed'` (lib-jitsi-meet:JitsiConferenceEvents.spec.ts:50-51).
3. Naming is mixed by history: snake_case values like `conference.audio_input_state_changed` coexist with camelCase values like `conference.bridgeBweStatsReceived` (lib-jitsi-meet:JitsiConferenceEvents.spec.ts:14, 21).
4. The unknown-members test closes the export set (lib-jitsi-meet:JitsiConferenceEvents.spec.ts:103-106).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests plus a client event-vocabulary fixture`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
