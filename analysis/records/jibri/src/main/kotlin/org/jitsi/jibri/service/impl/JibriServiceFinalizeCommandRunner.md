---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt
lang: kt
loc: 66
kind: source
priority: 1
target: recorder
subsystem: service.lifecycle
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessFactory.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceFinalizer.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
---
## Purpose

Runs the session finalize hook as an external process and waits for it. It is the only production `JibriServiceFinalizer` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt:26-29). Both the file-recording and SIP-gateway services run it last, in `stop()`.

## In the system

The `JibriServiceFinalizer` interface has one method, `doFinalize` (jibri:.../service/JibriServiceFinalizer.kt:19-21). `FileRecordingJibriService` rebuilds the injected finalizer in `init` as a `JibriServiceFinalizeCommandRunner` over `[finalizeScriptPath, sessionRecordingDirectory]` (FileRecordingJibriService.kt:114, 171-177) and calls `doFinalize()` after the browser quits (FileRecordingJibriService.kt:271). `SipGatewayJibriService` hard-codes `/opt/jitsi/jibri/finalize_sip.sh` and calls it at the end of `stop()` (SipGatewayJibriService.kt:67-70, 180). Process creation and output pumping come from `ProcessFactory` and `LoggingUtils.logOutputOfProcess` (LoggingUtils.kt:61).

## Behavior notes

1. An empty command is a no-op, logged at debug (JibriServiceFinalizeCommandRunner.kt:39-42).
2. It starts the command, then concurrently pumps the process output into the logger while blocking on `waitFor()` (lines 46-49). Blocking for the full script duration is explicit and by design (lines 33-36).
3. After the process exits, it waits up to 10 s for the log-pump future; on timeout or error it cancels the pump task (lines 51-59). The exit value is logged (line 60).
4. Every exception, including a failed `start`, is caught, logged, and swallowed: `doFinalize` never throws and never reports a status (lines 62-64). A failing finalize script cannot fail the session.

## Rust design

`fn run_finalize(command: &[String], log: &tracing::Subscriber) -> Result<(), FinalizeError>` in `crates/recorder/src/service`. `tokio::process::Command` starts the script; stdout and stderr are piped to tracing line-by-line via two spawned tasks; `child.wait().await` gates completion, and `tokio::time::timeout(10s, ...)` joins the pump tasks (fact 3). Like upstream, the caller treats a finalize failure as log-only: the trait method returns no error to the session (fact 4), but the port still returns `Result` so tests can assert the outcome. Empty command short-circuits (fact 1).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | This runs once per session on a control path; checklist items 1-5 (per-packet costs) do not apply |

## Tests and fixtures

No upstream unit test targets this class directly; `tests_to_port` is empty for that reason. The call path is covered by `src/test/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriServiceTest.kt:173-205` with `helpers/FinalizeMockHelper.kt` (start + waitFor called; skipped when nothing was recorded). The Rust port mirrors those cases with a fake script (one succeeding, one failing, one skipped) in the `service` module tests; no wire fixture is needed.

## Open questions

1. Upstream never surfaces the finalize exit code to the session state; confirm with the reviewer that log-only failure stays the contract (jibri:.../JibriServiceFinalizeCommandRunner.kt:62-64). blocked: not answerable from the corpus; needs port-time verification

## 