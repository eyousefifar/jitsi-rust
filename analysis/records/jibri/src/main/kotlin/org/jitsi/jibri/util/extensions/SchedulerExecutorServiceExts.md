---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/extensions/SchedulerExecutorServiceExts.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/extensions/SchedulerExecutorServiceExts.kt
lang: kt
loc: 44
kind: source
priority: 1
target: recorder
subsystem: recorder.util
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/Main.kt]]"
---
## Purpose

Two Kotlin extension functions that adapt `ScheduledExecutorService.scheduleAtFixedRate` and `schedule` to take a trailing lambda (jibri:src/main/kotlin/org/jitsi/jibri/util/extensions/SchedulerExecutorServiceExts.kt:24-44). Pure syntax glue over the JDK scheduler.

## In the system

Callers schedule jibri's recurring and deferred work on `TaskPools.recurringTasksPool`: process-alive polling (ProcessStatePublisher.kt:82), the selenium call status check every 15 s (JibriSelenium.kt:252), the one-minute webhook status refresh (Main.kt:87-92), the session usage timeout (JibriManager.kt:293), and the 200 ms pending-error delay in `XmppApi` (XmppApi.kt:346).

## Behavior notes

1. `scheduleAtFixedRate(period, unit, delay = 0, action)` forwards to the JDK fixed-rate schedule (SchedulerExecutorServiceExts.kt:29-34).
2. `schedule(delay = 0, unit = SECONDS, action)` forwards to the JDK one-shot schedule (SchedulerExecutorServiceExts.kt:40-44).
3. Fixed-rate semantics come from the JDK: executions of one task never overlap; a late execution shifts the series, and missed ticks fire back-to-back (JDK semantics, not in reference/ — unverified beyond standard behavior).
4. No cancellation wrapper is added here; callers keep the `ScheduledFuture` and cancel it themselves (e.g. ProcessStatePublisher.kt:82 stores `recurringProcessAliveTask`).

## Rust design

`decision: adapt`: the file exists for JVM API shape; the concept maps one-to-one onto tokio timers, so nothing is ported. Provide two helpers in the recorder crate: `schedule_at_fixed_rate(period, delay, name, f)` spawning a task that sleeps `delay`, then loops on `tokio::time::interval` with `MissedTickBehavior::Skip`, and `schedule(delay, name, f)` as a `tokio::time::sleep` task. `Skip` diverges from fact 3 (JDK fires missed ticks back-to-back), but every caller here re-reads current state per tick, so coalescing missed ticks is behavior-invisible and prevents burst pile-ups after a stall; the per-caller records (poll, check, refresh) confirm this on port. Cancellation returns the `JoinHandle` (fact 4).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Syntax glue; timer cost lives in the callers' records. Checklist item 3: tokio timers replace the parked scheduler thread, which is the design, not an optimization row |

## Tests and fixtures

No upstream test (JDK forwards). Acceptance: helpers fire, cancel, and coalesce missed ticks under `tokio::time::pause()`; covered in the consumers' tests.

## Open questions

1. `XmppApi`'s 200 ms delayed error IQ (XmppApi.kt:346) must not be coalesced or dropped; one-shot `schedule` has no tick semantics, so it is unaffected. Confirm when porting that record. blocked: not answerable from the corpus; needs port-time verification

## 