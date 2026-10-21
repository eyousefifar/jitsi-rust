---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt
lang: kt
loc: 56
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
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/StateTransitionTimeTracker.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]"
---

## Purpose

Ends the session gracefully when nobody else is in the call: if `isCallEmpty` stays true longer than `callEmptyTimeout`, return `SeleniumEvent.CallEmpty`, which the state machine maps to `ComponentState.Finished` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt:12-18; jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:52-54).

## In the system

First check in the fixed order, deliberately before the media check because an empty call also means no received media and must not look like an error (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:231-235). `JibriSeleniumOptions.emptyCallTimeout` configures it; the SIP gateway passes 30 minutes (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt:88). Default from config `jibri.call-status-checks.default-call-empty-timeout` (:52-54).

## Behavior notes

1. State is one `StateTransitionTimeTracker`: it records the instant the call first turned empty and clears it when the call is non-empty again (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt:31, 34; jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/StateTransitionTimeTracker.kt:33-39). It tracks the transition into the state, not the last occurrence.
2. `run` updates the tracker, then fires `CallEmpty` only when `now - transitionTime > callEmptyTimeout` (strictly greater, :36-44; StateTransitionTimeTracker.kt:41-43).
3. A call that flickers empty/non-empty restarts the clock every time it repopulates (:33-39); only continuous emptiness beyond the timeout ends the session.
4. The timeout value is logged at startup (:25-27) and again when the event fires, with the elapsed duration (:37-43).

## Rust design

Port as a plain struct `EmptyCallStatusCheck { tracker: StateTransitionTimeTracker, timeout: Duration }` implementing the `CallStatusCheck` trait. `StateTransitionTimeTracker` ports as `Option<Instant>` semantics: set on the first true after a false, cleared on false (port StateTransitionTimeTracker.kt:33-43 exactly). Keep the injected clock as a `now: fn() -> Instant` or `tokio::time::Instant` provider so tests can drive time; upstream injects `Clock` for the same reason (:22).

## Performance opportunities

None applies. One boolean probe and one timestamp comparison per 15 s round.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheckTest.kt` (mock page, fake clock): timeout fires only after continuous emptiness, resets when participants appear, strict-greater boundary. Pure logic; no fixtures.

## Open questions

none.
