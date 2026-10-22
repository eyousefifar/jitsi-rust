---
id: jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt
lang: kt
loc: 38
kind: test
priority: 2
target: recorder
subsystem: recorder.selenium.checks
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
---

## Purpose

Kotest spec for `LocalParticipantKickedStatusCheck`. It pins both outcomes of the check: a kick fires `SeleniumEvent.LocalParticipantKicked`; no kick fires nothing.

## In the system

Acceptance check for the check ported in [[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt]]. The spec mocks `CallPage` with MockK and builds one check per leaf (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt:12-18).

## Behavior notes

1. `isLocalParticipantKicked()` true -> `check.run(callPage)` returns `SeleniumEvent.LocalParticipantKicked` immediately (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt:21-27).
2. False -> `check.run` returns `null` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt:29-36).
3. `IsolationMode.InstancePerLeaf` gives each case a fresh check instance (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheckTest.kt:13).

## Rust design

Port as unit tests in the `crates/recorder::selenium::status_checks` module. Replace the MockK `CallPage` mock with a `CallPageProbe` trait; the test impl returns a fixed bool. The logic is sync, so the test needs no async runtime.

## Performance opportunities

None applies. The test covers a probe that runs once per 15 s poll round; no data path.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::selenium::status_checks` test module beside the source logic. No fixtures: the only inputs are two booleans.

## Open questions

none.
