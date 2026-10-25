---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt
lang: kt
loc: 110
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: medium
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 2
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessFactory.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
---
## Purpose

A supervised child process (ffmpeg and pjsua): launches it, republishes its `ProcessState` from a `ProcessStatePublisher`, optionally logs or forwards every stdout line, and stops it gracefully with an escalation ladder (jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:29-110). The graceful stop is SIGINT-based (via `ProcessWrapper`'s default stopper, jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt:47-51).

## In the system

Three construction sites: `FfmpegCapturer` (with a dedicated output logger, jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:58), `PjsuaClient` (bare, PjsuaClient.kt:59), . It extends `StatusPublisher<ProcessState>`; the capturer's status handler feeds `OutputParser.parse` ([jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/OutputParser.kt], FfmpegCapturer.kt:152). `ProcessFactory` and an optional `processStatePublisherProvider` are injection seams for tests (JibriSubprocess.kt:34-35).

## Behavior notes

1. `launch(command, env)` masks any argument starting with `--password` as `--password=****` in the start log (JibriSubprocess.kt:46-48).
2. Launch wiring: create process, start, create the publisher, and register `publishStatus` as its handler (JibriSubprocess.kt:49-54). The publisher emits a state per output line and a periodic alive-check when silent over 2 s (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt:60-96).
3. A reader task on the shared ioPool reads stdout line by line and sends each line to `processOutputLogger` and/or `outputLineHandler`; the task exists only when one of them is set (JibriSubprocess.kt:55-67). The stream is the merged stdout+stderr from `ProcessBuilder.redirectErrorStream(true)` (ProcessWrapper.kt:41-44).
4. Launch failure (null process or any throwable) resets `process` and publishes `ProcessState(ProcessFailedToStart(), "")` instead of throwing (JibriSubprocess.kt:68-75).
5. `stop()` order: stop the publisher's alive-check task first, then graceful stop via `stopAndWaitFor(10 s)` (SIGINT), then `destroyForciblyAndWaitFor(10 s)`, then wait 10 s for the reader task, then log the exit value; a still-running process is logged as an error, not escalated further (JibriSubprocess.kt:90-109).
6. `stop()` does not time out overall: worst case is roughly 30 s of waits plus the exit-value check (fact 5). The publisher's stop leaves the tail task running on purpose (upstream TODO, ProcessStatePublisher.kt:99-112).
7. The class does not serialize launch/stop: concurrent calls would race on `process`. Upstream callers serialize by usage; there is no internal guard (JibriSubprocess.kt:42-45). Unverified that no other caller exists beyond the three sites.

## Rust design

A `JibriSubprocess` struct in the recorder crate wrapping `tokio::process::Child` with `kill_on_drop(true)`:

- `launch(cmd, env)`: `Command::spawn` with stdout+stderr piped and merged by reading them into one line stream; publish `ProcessFailedToStart` on spawn error (fact 4).
- One reader task per child: `BufReader` over the merged stream, forwarding each line to `tokio::sync::mpsc` consumers (logger sink and/or line-handler sink). This replaces the ioPool `Callable` (fact 3) and the `ProcessStatePublisher`'s own `PublishingTail`, so one read serves all consumers.
- State publishing: a `watch`/`broadcast` channel carrying `ProcessState { running: RunningStatus, exit_code: Option<i32>, line: String }`, porting `ProcessState`/`AliveState` verbatim ([jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessState.kt]). Keep the 2 s silent-period alive check with a `tokio::time::interval` task (fact 2).
- `stop()`: SIGINT (fact 5's ladder), `wait` with 10 s timeout, then SIGKILL + 10 s, then join the reader task with 10 s; return the exit code. `tokio::process` supports SIGINT then kill natively; port the 10/10/10 timeouts as constants.
- Password masking moves into the launch log call (fact 1).

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): allocations per line: one String per line per reader, times up to three readers on the same stream (Tee branches + Tail + PublishingTail, ProcessWrapper.kt:89-93; ProcessStatePublisher.kt:56); copies: each line is read once per branch; locks/channels: none per line, but one parked ioPool thread per reader; syscalls: blocking reads, one set per branch; 10x scale: a jibri runs a handful of subprocesses, so absolute cost is small; the waste is structural, not load-driven. Technique: single-reader fan-out (docs/10#5 item 2).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One reader task with channel fan-out instead of Tee+Tail+PublishingTail (three threads, three reads of every line) | 3x fewer reads and threads per child; one String per line | low | Same bytes are read three times today; a single mpsc fan-out is the minimal correct shape (docs/10#5 items 1-3) |
| Async `wait` with timeout instead of blocked ioPool threads in stop | No parked thread per stopping child; 20-30 s stop waits no longer pin threads | low | Checklist item 3: blocking waits move onto the async runtime |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt`: it injects a mock `ProcessFactory`/`ProcessWrapper` and pins launch, status publishing, and the stop ladder (JibriSubprocessTest.kt:35-111). The Rust test substitutes a real short-lived child (`sleep`/`sh -c 'echo'`) since `tokio::process` is cheap to spawn. Fixtures: none beyond the test child commands.

## Open questions

1. Fact 7: confirm the full caller set (grep found FfmpegCapturer.kt:58 and PjsuaClient.kt:59 (two sites; the finalize runner uses ProcessFactory directly)) so the port keeps all usage shapes. Resolve when the finalize-runner record lands. blocked: deferred by design — resolve the finalize-runner record lands

## 