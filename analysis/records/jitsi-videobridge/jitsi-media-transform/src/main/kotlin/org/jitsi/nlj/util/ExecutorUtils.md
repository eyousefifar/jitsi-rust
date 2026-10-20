---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ExecutorUtils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ExecutorUtils.kt
lang: kt
loc: 40
kind: source
subsystem: media.util
priority: 0
target: bridge
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ExecutorUtilsKtTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt]]"
---

## Purpose

One extension function that shuts a Java `ExecutorService` down in two escalating stages, plus the exception it throws when both stages time out.

## In the system

`safeShutdown(timeout)` is used only by the module-test harnesses: `EndToEndHarness`, `RtpReceiverHarness`, `RtpSenderHarness`, and `RtpReceiverNoNewBufferTest` (grep over `reference/jitsi-videobridge`, verified 2026-10-20; usage sites include jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/EndToEndHarness.kt). No production code path calls it. Production shutdown lives in the `jvb` binary.

## Behavior notes

1. `ExecutorShutdownTimeoutException` is a plain `Exception` with a fixed message (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ExecutorUtils.kt:23).
2. `safeShutdown(timeout)` calls `shutdown()`, waits up to `timeout / 2` for termination; on timeout calls `shutdownNow()` (interrupts workers), waits another `timeout / 2`; if still running, throws `ExecutorShutdownTimeoutException` (ExecutorUtils.kt:26-40).
3. The upstream test verifies both outcomes: an interruptible blocked task shuts down cleanly; a task that swallows interrupts causes the timeout exception (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ExecutorUtilsKtTest.kt:33-55).

## Rust design

Drop. Reason: the file exists to retire JVM thread pools, and the Rust port has none — `tokio` owns task lifetime, endpoint processing runs as tasks over bounded channels (R-mx-006, docs/07-rust-port-architecture.md#4), and runtime shutdown replaces executor shutdown. The two-stage "graceful, then interrupt, then give up" idea survives as a documented shutdown procedure for the `bridge-server` binary (call `shutdown` on the shutdown channel, await tasks with a deadline, then drop the runtime), not as a library type. Nothing on the wire depends on this file, so dropping it cannot affect compatibility.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the file sits on no data path (test harnesses only). Allocations, copies, locks, syscalls: not applicable. At 10x scale: not applicable. No technique from docs/10 sections 2, 3, or 4 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Test-harness utility with no production caller |

## Tests and fixtures

`ExecutorUtilsKtTest.kt` has no Rust counterpart because the class is dropped. Its intent — shutdown must terminate within a deadline even with a stuck worker — transfers to a bridge-server integration test that drains endpoints under load. Track that under the shutdown test of the `bridge` binary, not here.

## Open questions

- none
