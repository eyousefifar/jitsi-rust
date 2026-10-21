---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt
lang: kt
loc: 16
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/TileSizeStatusCheck.kt]]"
---

## Purpose

The interface for the periodic call health checks. A check reads the call page and returns either a `SeleniumEvent` (something notable: dead session) or null (all fine) (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt:10-16).

## In the system

`JibriSelenium.startRecurringCallStatusChecks` builds the ordered check list (EmptyCall, MediaReceived, IceConnection, optional LocalParticipantKicked, service extras) and runs each check's `run(callPage)` every 15 s, stopping at the first non-null event (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:230-263). Services inject extras through `JibriSeleniumOptions.extraCallStatusChecks` — file/streaming recording adds `TileSizeStatusCheck` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:122-129).

## Behavior notes

1. One method: `run(callPage: CallPage): SeleniumEvent?` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt:15). Checks are stateful (they keep timestamps) but must tolerate being called repeatedly forever.
2. Returning non-null ends the check round early; order in the list is semantic (empty-call before media check, JibriSelenium.kt:231-233).
3. Exceptions are not part of the interface; the runner converts driver-level failures into `ChromeHung` (JibriSelenium.kt:265-279). Checks themselves avoid throwing by reading safe-default probes.

## Rust design

`trait CallStatusCheck { async fn run(&mut self, call_page: &mut dyn CallPage) -> Option<SeleniumEvent>; }` in `crates/recorder`. Keep the runner semantics outside the trait: ordered list, first-event-wins, exceptions handled by the session task. The extra-checks list becomes `Vec<Box<dyn CallStatusCheck>>`, preserving services' ability to append their own (tile size for recording).

## Performance opportunities

None applies. One trait declaration; called once per 15 s round.

## Tests and fixtures

No upstream test for the interface. Each implementation's test covers it. The Rust port adds one runner test: ordered checks, first non-null wins (port of JibriSelenium.kt:254-260 semantics, from the JibriSelenium record's lifecycle fixture).

## Open questions

none.
