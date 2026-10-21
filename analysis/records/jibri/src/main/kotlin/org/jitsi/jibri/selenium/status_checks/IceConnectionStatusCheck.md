---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt
lang: kt
loc: 46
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
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
---

## Purpose

Detects a dead media connection: if ICE is not "connected" for longer than `iceConnectionTimeout`, return `SeleniumEvent.IceFailedEvent`, which the state machine maps to `Error(IceFailed)` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt:12-15; jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:58-60). Unlike the empty-call check, an ICE failure is an error, so the recording ends unhealthy.

## In the system

Third in the fixed check order, after EmptyCall and MediaReceived (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:234-237). It reads `callPage.isIceConnected()`, which is `APP.conference.getConnectionState() == "connected"` on AppCallPage (jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/AppCallPage.kt:330-348) and `getConnectionStats().iceConnected` on ExternalAPIPage (ExternalAPIPage.kt:270-282). Timeout from config `jibri.call-status-checks.ice-connection-timeout` (:42-44).

## Behavior notes

1. State is a single `timeOfLastSuccess`, initialized to construction time so the initial connection gets the same timeout window (:22-23).
2. `run` refreshes `timeOfLastSuccess` when the call is empty OR ICE is connected — an empty call legitimately has no ICE connection and must not count toward failure (:28-32).
3. Only when the call is non-empty and ICE is down, and `now - timeOfLastSuccess > iceConnectionTimeout` (strictly greater), does it fire the event (:34-37).
4. A recovery (ICE back to connected) resets the window (:28-32); brief disconnects shorter than the timeout do not fail the session.

## Rust design

Plain struct `IceConnectionStatusCheck { time_of_last_success: Instant, timeout: Duration }` implementing `CallStatusCheck`. Port facts 1-3 exactly, including the empty-call escape hatch (fact 2) — it requires the check to read two probes (`isCallEmpty`, `isIceConnected`) per round, matching upstream. Inject the clock for tests like upstream's `Clock` (:18).

## Performance opportunities

None applies. Two probes and one comparison per 15 s round.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheckTest.kt` (mock page, fake clock): fires after the timeout while disconnected and non-empty; empty call suppresses and refreshes; recovery resets. Pure logic; no fixtures.

## Open questions

none.
