---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt
lang: kt
loc: 90
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium.checks
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/StateTransitionTimeTracker.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
---

## Purpose

`MediaReceivedStatusCheck` samples the jibri web client on each 15 s check tick. It detects two cases: media stopped flowing while other participants are unmuted (a safety net; the error `NoMediaReceived`), and all other participants stayed muted too long (an empty call; the graceful `CallEmpty`). It returns at most one `SeleniumEvent` per run (jibri:.../selenium/status_checks/MediaReceivedStatusCheck.kt:12-21).

## In the system

It implements `CallStatusCheck` (jibri:.../status_checks/CallStatusCheck.kt:10-17). `JibriSelenium` adds it second in the fixed check list, after `EmptyCallStatusCheck`, and the list runs on a 15 s schedule which stops at the first non-null event (jibri:.../selenium/JibriSelenium.kt:230-258). `CallEmpty` moves the Selenium state machine to `Finished`; `NoMediaReceived` errors it (jibri:.../selenium/SeleniumStateMachine.kt:52-57). The session error then stops the service through the manager handler (jibri:.../JibriManager.kt:267-274). One instance lives per joined call, owned by `JibriSelenium`.

## Behavior notes

1. State: `timeOfLastMedia` starts at construction, so jibri assumes it receives media until proven otherwise (MediaReceivedStatusCheck.kt:28-31). A `StateTransitionTimeTracker` tracks when all clients became muted (line 33).
2. `run` reads bitrates and participant counts from `CallPage` through injected JavaScript; `numParticipants` includes jibri, so it subtracts one (lines 36-42; jibri:.../selenium/pageobjects/CallPage.kt:34-70).
3. Jigasi participants report no mute state, so the check always counts them as muted (lines 43-45).
4. `allClientsMuted` is `numMuted + numJigasi == numParticipants` (line 45).
5. A non-zero download bitrate or an all-muted call refreshes `timeOfLastMedia`. This gives a call which just unmuted the full `noMediaTimeout` before the error fires (lines 52-57).
6. Outcome order: all-muted longer than `allMutedTimeout` returns `CallEmpty`; no media longer than `noMediaTimeout` while not all muted returns `NoMediaReceived`; otherwise null (lines 66-70).
7. Config: `jibri.call-status-checks.no-media-timeout` (default 3 minutes) and `jibri.call-status-checks.all-muted-timeout` (default 10 minutes) (lines 79-88; jibri:src/main/resources/reference.conf:218, 222).
8. Check order is load-bearing: `EmptyCallStatusCheck` runs first, so a call which went empty finishes as `Finished` and never reports a media error (JibriSelenium.kt:232-234).

## Rust design

A plain struct in `crates/recorder` under `selenium::checks`. Fields: `last_media: Instant`, the tracker port, an injected clock, and the two timeouts from config. The recurring check task owns it exclusively, so no lock is needed. Signature: `fn run(&mut self, call_page: &CallPage) -> Option<SeleniumEvent>`. `CallPage` stays a trait so tests inject a fake, like the upstream test does. The produced event feeds the Selenium state machine port ([jibri:.../SeleniumStateMachine.kt]).

## Performance opportunities

None applies. The check runs once per 15 s tick and its cost is one JavaScript evaluation in Chrome (JibriSelenium.kt:250-258), not local compute. Checklist items 1-4 (docs/10#5) are dominated by the browser round trip. At 10x scale nothing here breaks first; the browser does.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt` against a fake `CallPage`. No wire fixture is needed; this file touches no protocol directly. The event-to-state mapping it triggers is covered by the Selenium state machine record.

## Open questions

none.
