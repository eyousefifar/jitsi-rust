---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt
lang: kt
loc: 25
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
---

## Purpose

Defines the four session-scoped Selenium error values: `FailedToJoinCall`, `ChromeHung`, `NoMediaReceived`, `IceFailed`. Each is a `JibriError` with `ErrorScope.SESSION` and a human-readable detail string (jibri:src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt:22-25).

## In the system

`SeleniumStateMachine` wraps these four values in `ComponentState.Error(...)` as the terminal states of the Selenium component (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:44, 47, 56, 59). `JibriError.scope` decides health: a `SESSION` error only affects the current session and leaves Jibri healthy overall; a `SYSTEM` error marks the whole instance unhealthy (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt:29-38 area; jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt:19-25). All four errors here are `SESSION`, so a dead recording session must not take the recorder out of the pool.

## Behavior notes

1. Every error is an object (singleton), not a class. It carries no payload; the detail string is fixed (jibri:src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt:22-25).
2. Details: "Failed to join the call", "Chrome hung", "No media received", "ICE failed" (jibri:src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt:22-25). These strings surface in the XMPP API failure details, so they are observable.
3. `JibriError.shouldRetry()` defaults to true (jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt:25); none of the four override it, so every Selenium session error is retryable.

## Rust design

An enum `SeleniumError { FailedToJoinCall, ChromeHung, NoMediaReceived, IceFailed }` in `crates/recorder`, each variant carrying its fixed detail string via a `detail()` method. It implements the shared recorder `JibriError` trait with `scope: Session` and `should_retry: true`. `ComponentState::Error(SeleniumError)` mirrors the Kotlin sealed class. Faithful port; no behavior change.

## Performance opportunities

None applies. This file is four constants. It sits on no data path.

## Tests and fixtures

No upstream test targets this file. The strings are covered indirectly by `SeleniumStateMachineTest` error-path assertions (jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt:43-57). Add one Rust unit test asserting each variant's scope, detail string, and retry flag; the strings are wire-observable through the XMPP API and must not change.

## Open questions

none.
