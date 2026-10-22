---
id: jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt
repo: jibri
path: src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt
lang: kt
loc: 93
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt]]"
---

## Purpose

Shared test utilities for the jibri suite: a `within` polling assertion, duration extensions, and seams that swap the IO/scheduled pools and the process-output logger for test versions.

## In the system

Imported by `XmppApiTest` (in-place executor, `within`, durations) and the process/subprocess tests (pool and logger swaps). The `TaskPools` record names this seam as the reason its globals stay swappable.

## Behavior notes

1. `within(duration, func)` retries `func` until it stops throwing `AssertionError`, sleeping 500 ms between attempts, then fails with attempt count; non-assertion exceptions propagate immediately (jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt:36-53).
2. `Int.seconds`/`Int.minutes` are duration sugar (jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt:55-58).
3. `inPlaceExecutor` runs submitted tasks on the calling thread, which is how `XmppApiTest` makes async service startup synchronous (jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt:68-93).
4. The logger seam swaps `LoggingUtils.logOutput` for a test function and restores the default (jibri:src/test/kotlin/org/jitsi/jibri/helpers/Helpers.kt:60-66).

## Rust design

Port as `crates/recorder::test_support`: `within` becomes a `poll_until(deadline, f)` helper asserting with `tokio::time::timeout`; the executor seam disappears — `#[tokio::test]` on a current-thread runtime already runs tasks inline, and `tokio::time::pause()` replaces pool swapping per the `TaskPools` record's adapt decision. The logger seam becomes a `tracing` test subscriber. Keep `within`'s semantics: only assertion failures retry.

## Performance opportunities

none applies — a test-support file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty: test infrastructure, no assertions of its own. The only contract worth keeping is `within`'s retry-only-on-assertion rule; everything else is superseded by tokio test harness features. No fixtures.

## Open questions

none
