---
id: jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt
lang: kt
loc: 107
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
---

## Purpose

Drives `EmptyCallStatusCheck` with a `FakeClock` to pin when the `CallEmpty` event fires: only after continuous emptiness beyond the timeout, restarting on any repopulation.

## In the system

Acceptance check of the `EmptyCallStatusCheck` port (and the `StateTransitionTimeTracker` behavior it inherits). Injects a fake clock and a mocked `CallPage` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt:36-41).

## Behavior notes

1. A call empty from the start stays `null` through 35 s of elapsed checks and fires `CallEmpty` on the next run — the default timeout sits between 20 s and 35 s (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt:43-54).
2. A call with participants never fires, even after 10+ minutes (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt:55-64).
3. Going empty restarts the window: 31 s of continuous emptiness after repopulation fires `CallEmpty`, but participants returning before the timeout suppress the event forever (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt:65-87).
4. A custom 10-minute timeout fires only after ~10 min of continuous emptiness (nulls at 60 s and 9 min, event at 10 min 1 s) (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt:89-104).

## Rust design

Port as `crates/recorder::selenium::status_checks::empty_call::tests` with an injected clock (the source record's `now: fn() -> Instant` or tokio paused time) and a fake `CallPage` whose `is_call_empty` is switchable mid-test. Keep the exact elapsed-time sequences of facts 1, 3, and 4 as the assertions; they pin the strictly-greater comparison and the tracker restart.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::selenium::status_checks::empty_call::tests`. Vectors are the elapsed-time tables (15 s/20 s/35 s default; 10 min + 1 s custom) and the mock-switch points. No fixtures.

## Open questions

none
