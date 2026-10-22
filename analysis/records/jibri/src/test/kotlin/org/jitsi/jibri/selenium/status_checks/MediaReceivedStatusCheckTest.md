---
id: jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt
lang: kt
loc: 112
kind: test
priority: 2
target: recorder
subsystem: recorder.selenium.checks
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/pageobjects/CallPage.kt]]"
  - "[[jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt]]"
---

## Purpose

Kotest spec for `MediaReceivedStatusCheck`. It pins the timeout state machine that decides between `SeleniumEvent.CallEmpty` (all clients muted, no media) and `SeleniumEvent.NoMediaReceived` (media stopped, clients unmuted).

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]. The spec injects a `FakeClock` and a MockK `CallPage` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt:19-25), so every timeline is driven by hand, not by sleeps.

## Behavior notes

1. Media flowing (`bitrates == {"download": 1024}`) never fires across 10 rounds of 30 s (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt:29-39).
2. No media with all remote participants muted stays `null` until the clients-muted timeout (~15 min) then fires `CallEmpty`; jigasi participants count as muted (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt:40-71, 96-109).
3. Unmuting after a long muted stretch restarts the full no-media window: 1 s later, still `null` (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt:52-64).
4. No media, nobody muted -> `NoMediaReceived` only after `noMediaTimeout + 1 s`; media resuming inside the window resets it (jibri:src/test/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheckTest.kt:72-95).

## Rust design

Port into `crates/recorder::selenium::status_checks` tests. Port the `FakeClock` pattern as an injected `Clock` trait (the source already takes a clock; see source record). Test vectors to keep: the bitrates map `{"download": 0}` vs `{"download": 1024}`, and the elapse sequence 30 s x10, 45 s, 35 s, 1 s, 15 min.

## Performance opportunities

None applies. Timer logic on a 15 s poll; the tests are logic checks, not a data path.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder::selenium::status_checks` test module. The clock-injection seam is the load-bearing part: without it the timeout tests cannot be deterministic.

## Open questions

none.
