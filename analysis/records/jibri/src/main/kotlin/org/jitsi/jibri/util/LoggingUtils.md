---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt
lang: kt
loc: 72
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
---
## Purpose

Static helpers around process-output logging: `OutputLogger`/`logOutputOfProcess` pump a `ProcessWrapper`'s output lines into a logger on the ioPool, `createPublishingTail` is an overridable factory for the tail the process-state publisher uses, and `getLoggerWithHandler` builds a logger that writes only through one given `FileHandler` (jibri:src/main/kotlin/org/jitsi/jibri/util/LoggingUtils.kt:28-72).

## In the system

`ProcessStatePublisher` builds its line source via `createPublishingTail(process.getOutput(), ::onProcessOutput)` (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt:56). The finalize runner tracks script output with `logOutputOfProcess` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt:48). `FfmpegCapturer` and `JibriSelenium` build their dedicated output loggers with `getLoggerWithHandler` (FfmpegCapturer.kt:67; JibriSelenium.kt:446). `logOutput`/`createPublishingTail` are mutable vars so tests can swap implementations (LoggingUtils.kt:30, 54).

## Behavior notes

1. `OutputLogger` submits an ioPool task that loops `readLine() ?: break` and logs each line at info; the returned future completes at EOF (LoggingUtils.kt:35-48). The stream is the merged stdout+stderr of the child ([jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]:41-44).
2. `logOutputOfProcess` just applies the current `logOutput` function (LoggingUtils.kt:54-61); tests replace `logOutput` wholesale.
3. `createPublishingTail` defaults to the `PublishingTail` constructor; each line updates a volatile `mostRecentLine` and invokes the handler (LoggingUtils.kt:30; jibri:src/main/kotlin/org/jitsi/jibri/util/Tail.kt:71-95).
4. `getLoggerWithHandler(name, handler)` creates a `LoggerImpl` with parent handlers disabled and only the given handler attached (LoggingUtils.kt:69-72). This is what separates ffmpeg/browser output into their own files (see [jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/util/FfmpegFileHandler.kt]).
5. The reader tasks are uncancellable in practice: `OutputLogger`'s future is cancelled by the finalize runner on timeout/exception (JibriServiceFinalizeCommandRunner.kt:53-59, `cancel(true)` at :55/:58) (JibriServiceFinalizeCommandRunner.kt:48). Unverified whether anyone cancels it elsewhere.

## Rust design

Collapse into one line-pump utility in the recorder crate: `spawn_line_pump(stream, sinks) -> JoinHandle` using `tokio::io::BufReader::lines`, forwarding each line to a small `enum LineSink { Log, Handler(mpsc::Sender<String>) }` set. `getLoggerWithHandler` has no Rust analog: per-component log files come from `tracing` layer configuration (per-target file layers), so the function is dropped and the capability moves to logging setup. The test seam (mutable vars, facts 2-3) is replaced by injecting the sink set into `JibriSubprocess`/`ProcessStatePublisher` constructors.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): allocations: one String per line per pump; copies: one; locks/channels: none per line (volatile write per line in `TailLogic`, Tail.kt:34); syscalls: blocking reads; 10x scale: one pump per child process, bounded. Technique: async single-task pumps shared with the subprocess record's fan-out design.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Share one line pump per child across logging and state publishing (merge `OutputLogger` and `PublishingTail` consumers) | Removes one reader thread and one full re-read of the stream per child | low | Two tasks read the same bytes today (facts 1, 3); one pump with two sinks is behavior-equivalent (docs/10#5 item 2) |

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/util/LoggingUtilsKtTest.kt`: it feeds a piped stream and asserts lines reach the logger and that the future completes at EOF (LoggingUtilsKtTest.kt:50-67). The Rust test uses a duplex pipe or in-memory stream. Fixtures: none.

## Open questions

1. Fact 5: confirm nothing cancels the `OutputLogger` future mid-stream; the finalize runner only `get`s it. Resolve in the finalize-runner record. blocked: not answerable from the corpus; needs port-time verification

## 