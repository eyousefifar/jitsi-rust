---
id: jibri:src/test/kotlin/org/jitsi/jibri/helpers/FinalizeMockHelper.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/helpers/FinalizeMockHelper.kt
lang: kt
loc: 51
kind: test
priority: 2
target: recorder
subsystem: recorder.tests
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
---

## Purpose

Test double for a `ProcessWrapper` running the upload/finalize script: controllable exit code and an instantly-closing stdout pipe. Used by the finalize-path tests of `FileRecordingJibriServiceTest`.

## In the system

Consumed only by test code (the finalize cases at jibri:src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt:173-205, per the runner record). It stands in for the real script process.

## Behavior notes

1. `createFinalizeProcessMock(shouldSucceed)` returns a mock whose `waitFor` and `exitValue` answer 0 on success and 1 on failure (jibri:src/test/kotlin/org/jitsi/jibri/helpers/FinalizeMockHelper.kt:25-43).
2. `start` closes the piped output stream so the task reading the output returns at once instead of blocking (jibri:src/test/kotlin/org/jitsi/jibri/helpers/FinalizeMockHelper.kt:45-50).

## Rust design

Port as test-support in `crates/recorder::test_support`: a `FakeProcess` with a stored exit code and an in-memory writer that closes on start. The piped-stream dance exists because of JVM blocking IO; in Rust the equivalent is dropping the write half of a `tokio::io::duplex`, which the consumer must already handle. No mock framework needed — a small struct behind the subprocess trait from the `ProcessWrapper` record.

## Performance opportunities

none applies — a test-support file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty: this is test infrastructure, not an assertion set. The success/fail exit-code pair (0/1) is the only contract worth keeping; it feeds the finalize-cases described in the `JibriServiceFinalizeCommandRunner` record. No fixtures.

## Open questions

none
