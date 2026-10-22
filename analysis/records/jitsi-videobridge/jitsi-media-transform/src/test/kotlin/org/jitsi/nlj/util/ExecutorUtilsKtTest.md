---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ExecutorUtilsKtTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ExecutorUtilsKtTest.kt
lang: kt
loc: 64
kind: test
priority: 2
target: bridge
subsystem: media.util
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ExecutorUtils.kt]]"
---

## Purpose

Tests `Executor.safeShutdown(timeout)`: a shutdown that interrupts a blocked task succeeds; a task that swallows interrupts makes shutdown throw `ExecutorShutdownTimeoutException`.

## In the system

Tests the `safeShutdown` extension in `ExecutorUtils.kt` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ExecutorUtils.kt]]), used at transceiver shutdown.

## Behavior notes

1. A single-thread executor running a `queue.take()` (interruptible) shuts down within the 1 s timeout without error (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ExecutorUtilsKtTest.kt:32-44).
2. A `while(true) { try { queue.take() } catch (e: Exception) {} }` task defeats shutdown; `safeShutdown` throws `ExecutorShutdownTimeoutException` after the timeout (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ExecutorUtilsKtTest.kt:45-61).
3. Both leaves sleep 1 s first to ensure the task started — real wall-clock waiting (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ExecutorUtilsKtTest.kt:40, 56).

## Rust design

`decision: adapt`. Java executor semantics have no direct Rust equivalent; tokio task shutdown uses `JoinHandle::abort` and drop-based cancellation, where swallowing interrupts is not expressible the same way. Port the intent: a `shutdown(timeout)` helper for the bridge's worker handles that joins within the timeout and reports timeout as an error; test with an ignore-cancel task built on a loop the runtime cannot cancel (e.g. a blocking thread).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream test, and its Rust form is an adapted shutdown test in `crates/bridge::util::shutdown::tests` per the Rust design section. No fixtures.

## Open questions

none
