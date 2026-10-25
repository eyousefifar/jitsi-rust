---
id: jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/Error.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/Error.kt
lang: kt
loc: 25
kind: source
priority: 1
target: recorder
subsystem: recorder.sip.pjsua
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
---
## Purpose

Two pjsua (SIP client) error values. `RemoteSipClientBusy` is the busy signal from the remote SIP side. `PjsuaExitedPrematurely` carries the exit code of a pjsua process that died.

## In the system

Both extend `JibriError` with `ErrorScope.SESSION` (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/Error.kt:22-25). `PjsuaClient` publishes them inside `ComponentState.Error` from its process-status handler: exit code 2 maps to `RemoteSipClientBusy`, any other non-zero code maps to `PjsuaExitedPrematurely` (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:73-92). The status pipeline then aggregates them via `JibriStatusManager`.

## Behavior notes

1. `RemoteSipClientBusy` is a stateless object with fixed detail `"Remote side busy"` and SESSION scope (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/Error.kt:22).
2. `PjsuaExitedPrematurely` carries the exit code in its detail string `"Pjsua exited with code $exitCode"`; scope is SESSION (Error.kt:24-25).
3. Neither overrides `shouldRetry`, so both default to retry-allowed (jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt:21-25).
4. Exit code 0 is not an error here: `PjsuaClient` maps it to `ComponentState.Finished`; code 2 is the busy error (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:75-86).

## Rust design

Two variants of the shared `JibriError` enum (see [jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]): `RemoteSipClientBusy` and `PjsuaExitedPrematurely { exit_code: i32 }`. `scope()` returns SESSION and `should_retry()` returns true for both. The detail strings are formatted only for logs, so they can be built lazily.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One allocation per error, on a failure path that ends the session.

## Tests and fixtures

No upstream test targets this file. Acceptance checks in the `JibriError` port: both variants return SESSION scope, `should_retry == true`, and exit code 2 classification (fact 4) is pinned by the pjsua status-handler unit test. Fixtures: none.

## Open questions

1. Whether exit code 2 reliably means "remote busy" for the pinned pjsua build is unverified. Resolve by testing the pjsua.sh script's exit codes once the SIP gateway port starts. blocked: testing the pjsua — not answerable statically in this pass

## 