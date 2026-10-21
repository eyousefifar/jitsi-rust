---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceFinalizer.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/JibriServiceFinalizer.kt
lang: kt
loc: 22
kind: source
priority: 1
target: recorder
subsystem: recorder.service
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt]]"
---

## Purpose

The `JibriServiceFinalizer` interface: one method, `doFinalize()`, which a service calls after a session ends to run post-session work, in practice the finalize script (jibri:.../service/JibriServiceFinalizer.kt:19-22).

## In the system

One implementation exists: `JibriServiceFinalizeCommandRunner`, which runs a command and blocks until it completes (jibri:.../service/impl/JibriServiceFinalizeCommandRunner.kt:26-49, 60). `FileRecordingJibriService` takes an optional finalizer as a constructor parameter but always overwrites it in its init block with a runner over `[finalizeScriptPath, sessionRecordingDirectory]` (jibri:.../service/impl/FileRecordingJibriService.kt:114, 171-177), and calls it at the end of `stop()` (line 271).

## Behavior notes

1. The interface declares `doFinalize()` with no arguments and no result (JibriServiceFinalizer.kt:19-22).
2. The runner blocks by design for as long as the finalize script runs, and waits up to 10 more seconds for log draining (JibriServiceFinalizeCommandRunner.kt:33-49, 52-59).
3. `FileRecordingJibriService.stop()` skips the finalizer entirely when no media was recorded (FileRecordingJibriService.kt:224-237).

## Rust design

`trait JibriServiceFinalizer { async fn do_finalize(&self) }` in `crates/recorder`. The default implementation spawns the finalize command with `tokio::process::Command`, streams its output into the log, and awaits exit. The blocking-by-design semantics of fact 2 become an awaited task; the session task must still `await` it before reporting `Finished`, because the manager frees the instance only after `stop()` returns (jibri:.../JibriManager.kt:310-341). Keep the exact invocation shape `[script, session_dir]`.

## Performance opportunities

None applies. One process spawn per session end, off every hot path.

## Tests and fixtures

No dedicated upstream test exists for the interface; the runner is exercised through `FileRecordingJibriServiceTest` (jibri:src/test/kotlin/org/jitsi/jibri/service/impl/). `tests_to_port` is empty for that reason. The Rust unit test runs a fake finalize command (a shell script that creates a marker file) and asserts ordering after `stop`.

## Open questions

none.
