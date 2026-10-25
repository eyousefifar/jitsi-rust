---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt
lang: kt
loc: 113
kind: source
priority: 1
target: recorder
subsystem: recorder.subprocess
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["ffmpeg-output/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/extensions/SchedulerExecutorServiceExts.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/TaskPools.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]]"
---
## Purpose

Turns a live child process into a stream of `ProcessState` updates. It publishes one update per stdout line, plus a timer-driven update when the process goes quiet, so consumers learn about both output and exit.

## In the system

`JibriSubprocess` is the only constructor: it owns a default provider and accepts an override for tests (jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:35, 38-39, 53). It extends `StatusPublisher<ProcessState>`, so updates fan out synchronously to registered handlers (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt:33-37; jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt:52-55). The ffmpeg chain is the main consumer: capturer handler parses the update and drives `FfmpegStatusStateMachine` (FfmpegCapturer.kt:139-153; FfmpegStatusStateMachine.md facts 6-7).

## Behavior notes

1. Construction wires a `PublishingTail` on `process.getOutput()` whose callback is `onProcessOutput`, then starts the alive-check timer (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt:55-58; PublishingTail at jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt:71-95).
2. Every output line updates the timestamp, then publishes `ProcessState(ProcessRunning(), line)` — always RUNNING, even if the process just died. The in-file comment explains why: log lines lag the process's true state, and a stale line paired with an EXITED state would mislead (ProcessStatePublisher.kt:60-72).
3. The timer runs on the single-threaded recurring pool with initial delay 5 s and period 2 s (ProcessStatePublisher.kt:82; extension signature at jibri:src/main/kotlin/org/jitsi/jibri/util/extensions/SchedulerExecutorServiceExts.kt:29-34 maps the call to `scheduleAtFixedRate(action, delay=5, period=2, SECONDS)`).
4. The timer publishes only when more than `NO_OUTPUT_TIMEOUT = 2 s` passed since the last line; its payload is the true alive state (`ProcessRunning` or `ProcessExited(exitValue)`) plus the tail's most recent line (ProcessStatePublisher.kt:52, 85-87).
5. The timer's `publishStatus` is submitted to `TaskPools.ioPool` so the cancel of the recurring task never happens on its own thread (ProcessStatePublisher.kt:88-93).
6. `stop()` cancels the timer but deliberately does NOT stop the tail (ProcessStatePublisher.kt:99-112). Consequence: lines written during shutdown still flow to consumers. This is load-bearing — the ffmpeg `Exiting ... signal 2` line reaches the state machine after stop is initiated and classifies as FINISHED (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt:96-102; OutputParser.md fact 4). The in-file TODO records the accepted cost: a duplicate `stopService` can result (ProcessStatePublisher.kt:101-111).
7. The alive state getter reads `process.isAlive` / `process.exitValue` on demand, so a timer tick racing an exit can observe either state (ProcessStatePublisher.kt:42-49).

## Rust design

One task per subprocess, owned by the subprocess module:

- `tokio::select!` over the merged child-output line stream (from the ProcessWrapper port's pump) and a 2 s `tokio::time::interval` started after a 5 s initial delay.
- State in the task: `last_line: String`, `last_output_at: Instant`. On a line: update both, publish `ProcessState::Running` with the line (fact 2). On a tick where `last_output_at` is older than 2 s: query child liveness and publish the true state with `last_line` (facts 3-4). The single-task design removes the upstream ioPool hop (fact 5).
- Publishing through a `tokio::sync::watch` channel of `ProcessState` (consumers only need the latest), per the NotifyingStateMachine and FfmpegStatusStateMachine records' design.
- `stop()` cancels the interval but keeps draining lines until EOF (fact 6). Preserve the observable behavior: a FINISH-classified line still arrives after stop is initiated. Handle the duplicate-stop consequence in the service layer, which must treat a repeated stop as idempotent; do not re-add `tail.stop()`.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): not a data path — one line per ffmpeg status line plus one tick per 2 s. Allocations: one String per line, irreducible (the line is the payload). Copies: one. Locks: none in the port (upstream hops threads at :61 and :88-93). Syscalls: one read per line, irreducible. At 10x scale: nothing breaks; output rate scales with ffmpeg verbosity, which is bounded. Section 2/3/4 techniques do not apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Merge the line pump and the 2 s timer into one `select!` task | Removes the AtomicLong timestamp, the per-line cross-thread hop to handlers, and the per-publish ioPool submit (ProcessStatePublisher.kt:61, 88-93) | low | Checklist items 3 and 6: two threads and three hops per update collapse to one task; behavior identical by construction |

## Tests and fixtures

No upstream test targets this file; `JibriSubprocessTest.kt` injects a publisher provider instead of testing this class (JibriSubprocess.kt:35). Reason `tests_to_port` is empty: port coverage comes from a new tokio test with a fake line source asserting facts 2, 4, and 6 (line publish claims Running; quiet tick publishes true state; stop keeps draining). Fixtures reuse `ffmpeg-output/` lines from the OutputParser record.

## Open questions

1. The timer tick can race process exit and publish `ProcessRunning` for a process that died in the same instant (fact 7). Upstream accepts this; the next tick or the subprocess layer corrects it. Confirm during the JibriSubprocess port that no consumer depends on a final guaranteed Exited publish. Resolve by reading the consumer records once written; currently unverified. blocked: reading the consumer records once written; currently unverified — not answerable statically in this pass

## 