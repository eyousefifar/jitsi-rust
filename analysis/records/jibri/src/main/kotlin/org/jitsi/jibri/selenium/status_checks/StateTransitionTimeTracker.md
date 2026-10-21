---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/StateTransitionTimeTracker.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/status_checks/StateTransitionTimeTracker.kt
lang: kt
loc: 44
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium.checks
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [std::time]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
---

## Purpose

Tracks the instant at which a boolean condition became continuously true, and whether it has stayed true longer than a timeout. It stores the transition, not the last occurrence of the event (jibri:.../selenium/status_checks/StateTransitionTimeTracker.kt:23-28).

## In the system

Two users, both status checks in the same package: `EmptyCallStatusCheck` (callWentEmptyTime, EmptyCallStatusCheck.kt:31) and `MediaReceivedStatusCheck` (clientsAllMutedTransitionTime, MediaReceivedStatusCheck.kt:33). Both run on the single 15 s recurring check task, so access is serialized by the caller (JibriSelenium.kt:250-258).

## Behavior notes

1. State is one nullable `Instant` (StateTransitionTimeTracker.kt:30).
2. `maybeUpdate(true)` records the clock only when no timestamp exists yet; `maybeUpdate(false)` clears it. So the stored value is the start of the current continuous true streak (lines 33-39).
3. `exceededTimeout` is false while no timestamp exists, else compares against the clock (lines 41-43).
4. The class is not synchronized. Both callers run on JibriSelenium's single recurring task, so the caller's serialization is the safety argument (JibriSelenium.kt:245-258).

## Rust design

`struct StateTransitionTimeTracker { since: Option<Instant> }` with `fn maybe_update(&mut self, occurred: bool, now: Instant)` and `fn exceeded(&self, timeout: Duration, now: Instant) -> bool`. The clock becomes an explicit `now` argument instead of a held `Clock` object. That keeps the type pure and trivially testable. It lives next to the check structs in `crates/recorder/src/selenium/checks.rs`.

## Performance opportunities

None applies. It is two branches on timestamps, executed once per 15 s tick per check (checklist items 1-4 in docs/10#5 are all zero-cost here; item 5: nothing breaks at any scale).

## Tests and fixtures

Reason for empty `tests_to_port`: upstream has no dedicated test for this class; `EmptyCallStatusCheckTest` and `MediaReceivedStatusCheckTest` exercise it indirectly (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/). The Rust port gets a small direct unit test for the three cases in facts 2-3; no fixtures needed.

## Open questions

none.
