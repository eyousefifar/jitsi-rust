---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt
lang: kt
loc: 57
kind: source
priority: 2
target: focus
subsystem: focus.runtime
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/Main.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo-common/src/test/kotlin/org/jitsi/jicofo/mock/InPlaceExecutors.kt]]"
---
## Purpose

The focus's two shared executor services: an unbounded cached thread pool for IO tasks and a 3-thread daemon scheduled pool for timers (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/TaskPools.kt:29-45). Nearly every async handoff in jicofo goes through them.

## In the system

Static `@JvmStatic var`s, swappable for tests via `resetIoPool`/`resetScheduledPool` (TaskPools.kt:32-49). `shutdown()` stops both (TaskPools.kt:51-55), called from `Main` on exit (jicofo/src/main/java/org/jitsi/jicofo/Main.java:79, 118). `JicofoMetricsContainer` builds its `MetricsUpdater` on `scheduledPool` (jicofo-common/src/main/kotlin/org/jitsi/jicofo/metrics/JicofoMetricsContainer.kt:28). Users include `FocusManager.kt:168`, `Participant.kt:23`, `RateLimitedStat.kt:20`, `LoadRedistributor.kt:49`, `VisitorConnectionMonitor.kt:52`, `JigasiIqHandler.kt:94`, `ConferenceIqHandler.kt:291`, `VisitorsManager.kt:75`, `ChatRoomRoleManager.kt:54`, and `JibriSession.java:687` (grep of `TaskPools.` call sites).

## Behavior notes

1. `ioPool` is a cached thread pool named "Jicofo Global IO Pool", non-daemon threads (TaskPools.kt:29-30). Unbounded: every `submit`/`execute` grows it under load.
2. `scheduledPool` has 3 daemon threads named "Jicofo Global Scheduled Pool" (TaskPools.kt:39-42).
3. The pools are mutable globals so tests can inject a synchronous or instrumented executor; the jibri webhook test uses the same pattern (resetIoPool/resetScheduledPool, TaskPools.kt:35-37, 47-49).
4. The scheduled pool backs all timers: periodic metrics, rate limiting, load redistribution, and pending-status timeouts (users in In the system; `JibriSession.java:687` schedules with a per-call delay).

## Rust design

No port of the file itself: `tokio` replaces both pools. IO submissions become `tokio::task::spawn` on the focus runtime; scheduled work becomes `tokio::time::sleep`/`interval` tasks spawned per timer (doc 07 names tokio). The one structural need is a startup/shutdown owner for the runtime, which the `focus-server` app binary fills (docs/07, apps/). The mutability-for-tests pattern disappears: tokio's `start_paused` time testing replaces executor injection.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the unbounded cached thread pool with the shared tokio runtime | Removes thread-per-task growth under join storms; idle threads cost memory and scheduler noise | low | Checklist item 3 (docs/10-performance-playbook.md#5): every IQ handler offload currently parks a thread; an async task costs bytes |

## Tests and fixtures

`tests_to_port` is empty: the file has no upstream test and its behavior dissolves into the tokio runtime. Acceptance is indirect: the ported tests of its users (Participant, ConferenceIqHandler, and the rest) must pass on the shared runtime. decision: port is recorded as adapt-in-place; the Rust design section states the replacement.

## Open questions

1. Whether any code depends on executor serialization ordering (FIFO within ioPool); tokio's multi-thread scheduler does not preserve submission order. Resolve by checking whether any user submits ordered task chains (grep at port time). blocked: port-time grep: confirm no submitter relies on FIFO ordering within ioPool before choosing a multi-thread scheduler
