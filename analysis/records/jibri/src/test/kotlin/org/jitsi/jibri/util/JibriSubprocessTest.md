---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt
lang: kt
loc: 118
kind: test
priority: 2
target: recorder
subsystem: recorder.util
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
---

## Purpose

Pins `JibriSubprocess` state plumbing: it stays quiet until the child process reports, bubbles child states up verbatim, converts a failed spawn into `ProcessFailedToStart`, and escalates stop when a graceful shutdown refuses.

## In the system

Acceptance check for [[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]. The spec injects a mocked `ProcessFactory`, `ProcessWrapper`, and `ProcessStatePublisher`, captures the publisher's handler, and swaps the output logger for a no-op via the test helper (jibri:src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt:38-71; jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt:60-66).

## Behavior notes

1. `launch` publishes nothing by itself: before the child reports, the subscriber list stays empty (jibri:src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt:76-81).
2. A child state (`ProcessState(ProcessRunning(), "most recent output")`) arrives at the subscriber unchanged (jibri:src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt:82-89).
3. If `process.start()` throws, the first published state has running state `ProcessFailedToStart` (jibri:src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt:91-98).
4. `stop` before `launch` is a no-op; if `stopAndWaitFor` returns false, the wrapper escalates to `destroyForciblyAndWaitFor` (jibri:src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt:100-115).

## Rust design

Port into the `crates/recorder` util tests over the tokio-process port of JibriSubprocess. Model the seams as traits (`ProcessFactory`, child handle); the publisher becomes a broadcast/watch channel, and fact 2 asserts the exact state value is received. Fact 4 maps to the graceful-then-kill ladder in the Rust wrapper.

## Performance opportunities

None applies. One subprocess per ffmpeg/pjsua session; the state channel carries a handful of events per minute.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder` util test module next to the JibriSubprocess port. No fixtures.

## Open questions

none.
