---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessFactory.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/ProcessFactory.kt
lang: kt
loc: 27
kind: source
priority: 1
target: recorder
subsystem: recorder.subprocess
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt]]"
---

## Purpose

A one-method factory that builds `ProcessWrapper` objects. It carries no logic of its own.

## In the system

Injected as a constructor default into `JibriSubprocess` (jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt:34), `FileRecordingJibriService` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:112), `SipGatewayJibriService` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt:66), and `JibriServiceFinalizeCommandRunner` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/JibriServiceFinalizeCommandRunner.kt:27). Direct `createProcess` callers in main: `JibriSubprocess.launch` (JibriSubprocess.kt:49) and the finalize runner (JibriServiceFinalizeCommandRunner.kt:46).

## Behavior notes

1. `createProcess(command, parentLogger, environment)` constructs `ProcessWrapper(command, parentLogger, environment)` with all defaults (jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessFactory.kt:22-26).
2. The class exists as a test seam: every service test mocks it to return a mock process (jibri:src/test/kotlin/org/jitsi/jibri/util/JibriSubprocessTest.kt:65; FileRecordingJibriServiceTest.kt:174, 189; SipGatewayJibriServiceTest.kt:145, 171).

## Rust design

Drop reason: this is a dependency-injection shim for JVM mocking, not behavior. In Rust, child-process creation is a plain function over `tokio::process::Command`; tests inject a fake runner at the `JibriSubprocess` port boundary instead of a process factory. The real behavior — argument list, environment, and lifecycle — is specified by the [jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt] record. Dropping the factory loses nothing observable.

## Performance opportunities

None applies. One struct construction per process launch.

## Tests and fixtures

No direct upstream test. The seam's test value is covered by `JibriSubprocessTest.kt`, listed in the subprocess record. Reason `tests_to_port` is empty.

## Open questions

none.
