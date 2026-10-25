---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt
lang: kt
loc: 39
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/NameableThreadFactory.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tee.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/webhooks/v1/WebhookClient.kt]]"
---
## Purpose

`TaskPools` holds two JVM-wide executor pools: a cached thread pool for one-off IO work and a single-thread scheduled executor for recurring tasks. The `var` fields let tests swap in mock executors (jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt:23-28).

## In the system

It is the concurrency backbone of jibri; callers include `Main` (webhook refresh, Main.kt:87), `JibriManager` (async service start at JibriManager.kt:302, usage timeout at :293), `JibriSelenium` (status checks at :248, :252, :357), `ProcessStatePublisher` (alive polling at :82, :88), `XmppApi` (pending-error delay at :346), `WebhookClient` (fan-out at :93, :113), and the stream pumps `Tail`/`Tee` (Tail.kt:55, 79; Tee.kt:98).

## Behavior notes

1. `DefaultIoPool` is an unbounded cached thread pool named "IO Pool"; `DefaultRecurringTaskPool` is a single-thread scheduled executor named "Recurring Tasks Pool" (TaskPools.kt:31-34).
2. `ioPool` and `recurringTasksPool` are mutable globals precisely so tests can replace them (TaskPools.kt:36-37); `WebhookClientTest` swaps `ioPool` for an in-place executor (WebhookClientTest.kt:93, 97).
3. Recurring jobs are independent (process polling, selenium checks, webhook refresh), so the single recurring thread serializes unrelated timers; scheduling only, execution of `WebhookClient` launches goes back to the ioPool (WebhookClient.kt:93, 113).
4. No backpressure: the cached pool grows without bound under load (TaskPools.kt:31-32).

## Rust design

`decision: adapt`: JVM executor glue maps to the tokio runtime; no file is ported. One tokio runtime serves both roles. Each recurring job becomes its own `tokio::spawn`ed task using `tokio::time::interval` (see the SchedulerExecutorServiceExts record); one-shot IO becomes `tokio::spawn`. The single-thread constraint of `DefaultRecurringTaskPool` is an implementation artifact; jobs are independent, so running them on the multithread runtime is safe. The test seam (fact 2) becomes `tokio::time::pause()` plus injected handles. Give each recurring task a `tracing` task name to keep log parity with the named thread factories.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | The pools idle between jobs; their cost is threads, which the tokio port removes by design. No per-item data path runs here (checklist item 5) |

## Tests and fixtures

None upstream (the file is the seam, not the tested logic). Acceptance for the port: recurring jobs fire on the test clock and cancel cleanly; covered in the consumers' tests.

## Open questions

1. `Main` uses both pools; when porting its record, confirm no hidden assumption that recurring tasks never overlap (JDK fixed-rate already forbids overlap for one task; JDK semantics, not in reference/). blocked: not answerable from the corpus; needs port-time verification

## 