---
id: jibri:src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt
lang: kt
loc: 88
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
---

## Purpose

Pins `LoggingUtils.logOutputOfProcess`: every line of a process stream reaches the logger, in order, and the returned task completes with `true` when the stream hits EOF.

## In the system

`logOutputOfProcess` lives in [[jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt]]; this spec is its only test (the worklist gives it `test_of: null`). The spec feeds a real `PipedInputStream`/`PipedOutputStream` pair through a mocked `ProcessWrapper.getOutput` (jibri:src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt:42-48).

## Behavior notes

1. Writing `0\n`..`4\n` produces exactly five `logger.info` calls, and the captured lines equal `"0".."4"` in write order (jibri:src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt:50-65).
2. Closing the pipe after the writes completes the returned future; `get()` yields `true` (jibri:src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt:67-86).
3. Assertions poll with the `within(5.seconds)` helper instead of sleeping (jibri:src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt:59-60; jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt:36-53).

## Rust design

Port into the `crates/recorder` util tests over the async line-pump port: feed a `tokio::io::duplex` or pipe, split lines, and assert the five-line order; EOF resolves a `JoinHandle` returning `true`. Fact 3's polling becomes awaiting the handle (no polling needed in async).

## Performance opportunities

None applies. One reader task per subprocess, one line at a time from ffmpeg/pjsua output.

## Tests and fixtures

decision: port. This record is the test; port it into the `crates/recorder` util test module. No fixtures; the pipe pair is built in-test.

## Open questions

none.
