---
id: jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt
lang: kt
loc: 71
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
---

## Purpose

Pins the selenium state machine's startup transitions: join -> running, join-failure -> error, error latching (no further updates), and invalid transitions throwing.

## In the system

Acceptance check of the `SeleniumStateMachine` port. Registers a transition collector via `onStateTransition` and drives `transition(...)` directly (jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt:31-39).

## Behavior notes

1. From `StartingUp`, `CallJoined` produces exactly one update: `StartingUp -> Running` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt:41-48).
2. `FailedToJoinCall` from `StartingUp` transitions to an `Error` state; a subsequent `CallEmpty` event fires no further update — the error state is terminal for updates (jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt:49-61).
3. `NoMediaReceived` from `StartingUp` is an invalid transition and throws (jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt:62-68).

## Rust design

Port as `crates/recorder::selenium::state_machine::tests`. Per the source record's design, `transition` returns `Result<Transition, InvalidTransition>` instead of throwing, so fact 3 asserts the typed error and that the machine state is unchanged. Facts 1-2 map one-to-one over the transition log. Add the missing-table cases (the source record asks for an exhaustive matrix) only if the upstream facts cover them; this file pins the three above.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; target `crates/recorder::selenium::state_machine::tests`. Vectors are just the event names (`CallJoined`, `FailedToJoinCall`, `CallEmpty`, `NoMediaReceived`) and the `StartingUp -> Running` pair. No fixtures.

## Open questions

none
