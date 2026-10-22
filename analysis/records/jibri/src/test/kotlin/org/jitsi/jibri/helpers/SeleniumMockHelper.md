---
id: jibri:src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt
lang: kt
loc: 33
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
---

## Purpose

Fake `JibriSelenium` for the service tests: a relaxed mock that captures temporary handlers and replays `ComponentState` events on demand, mimicking `StatusPublisher#addStatusHandler` semantics.

## In the system

Consumed by the service-layer tests (`FileRecordingJibriServiceTest`, `SipGatewayJibriServiceTest` per the selenium record). It is the seam that lets those tests drive selenium outcomes without a browser.

## Behavior notes

1. The mock captures every handler registered through `addTemporaryHandler` and `addStatusHandler`; status handlers forward to the temporary-handler list so both paths see the same events (jibri:src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt:14-24).
2. `startSuccessfully()` fires `ComponentState.Running` through every captured handler; `error(JibriError)` fires `ComponentState.Error(error)` (jibri:src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt:26-33).
3. `setParticipantProperties(any())` always returns true (jibri:src/test/kotlin/org/jitsi/jibri/helpers/SeleniumMockHelper.kt:23).

## Rust design

Port as `crates/recorder::test_support::fake_selenium`: a struct implementing the `JibriSelenium` trait that stores registered handlers (or `watch`/`mpsc` senders per the `NotifyingStateMachine` adapt decision) and offers `start_successfully()` / `error(JibriError)` driving the same two states. No mock framework; ~30 lines.

## Performance opportunities

none applies — a test-support file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty: test infrastructure. The contract worth keeping is the two-state replay (Running / Error) and handler capture, which the ported service tests assert against. No fixtures.

## Open questions

none
