---
id: lib-jitsi-meet:JitsiTrackErrors.spec.ts
repo: lib-jitsi-meet
path: JitsiTrackErrors.spec.ts
lang: ts
loc: 60
kind: test
priority: 2
target: client
subsystem: client.track
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["JitsiTrackErrors.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiTrackErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiTrackError.ts]]"
---
## Purpose

Regression guard for the public string constants of `JitsiTrackErrors`. The test is brittle on purpose. Any rename, value change, or extra export fails the test until a human updates it.

## In the system

Karma unit test. It imports every export of `JitsiTrackErrors.ts` and pins each value. The jitsi-meet app and lib-jitsi-meet internals consume the same strings, so the test guards the client API surface.

## Behavior notes

1. Pins 13 getUserMedia and track error strings, for example `PERMISSION_DENIED = 'gum.permission_denied'` and `TRACK_NO_STREAM_FOUND = 'track.no_stream_found'` (lib-jitsi-meet:JitsiTrackErrors.spec.ts:25-53).
2. `SCREENSHARING_NOT_SUPPORTED_ERROR` uses the `'gdm.'` prefix while all other screenshare errors use `'gum.'` (lib-jitsi-meet:JitsiTrackErrors.spec.ts:30, 46).
3. The unknown-members test closes the export set (lib-jitsi-meet:JitsiTrackErrors.spec.ts:56-59).

## Rust design

No Rust code. Port the assertion set as a `(member, exact string)` fixture table. The Rust client workstream consumes the table as a conformance check; the stock client stays untouched (docs/05, R-cl-001).

## Performance opportunities

None applies. The file holds compile-time string equality checks. It runs no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port as `crates/protocol unit tests (constant registry with exact strings)`. Fixture: `analysis/fixtures/client-constants/` holding the pinned strings. No wire capture needed.

## Open questions

none.
