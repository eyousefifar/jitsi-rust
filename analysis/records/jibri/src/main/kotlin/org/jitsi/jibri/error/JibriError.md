---
id: jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/error/JibriError.kt
lang: kt
loc: 27
kind: source
priority: 1
target: recorder
subsystem: recorder.error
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/util/Error.kt]]"
---
## Purpose

The base error type of jibri: a `scope` (SESSION or SYSTEM), a `detail` string, and a `shouldRetry` policy that defaults to true (jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt:21-27). The scope decides whether the whole instance becomes unhealthy; `shouldRetry` decides whether the requester may try again.

## In the system

Every concrete error subclasses this class. Known subtypes: the ffmpeg family in [jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/Errors.kt] (`FfmpegFailedToStart` SYSTEM; `FfmpegUnexpectedSignal`, `BadRtmpUrl`, `BrokenPipe`, `QuitUnexpectedly` SESSION; `BadRtmpUrl` never retries), `BadRequest` ([jibri:src/main/kotlin/org/jitsi/jibri/error/BadRequest.kt]), and others under service/sipgateway packages (unverified full list). `ComponentState.Error` wraps a `JibriError` (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt:28-30). The APIs read `shouldRetry()` when reporting failures to requesters (jibri:src/main/kotlin/org/jitsi/jibri/api/xmpp/XmppApi.kt:361; jibri:src/main/kotlin/org/jitsi/jibri/api/http/HttpApi.kt:169).

## Behavior notes

1. `scope` values and their meaning (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt:36-47): SESSION errors affect only the current session and leave jibri healthy; SYSTEM errors are unrecoverable and put jibri in an unhealthy state.
2. `shouldRetry()` defaults to true; subtypes override to false (`BadRtmpUrl` at Errors.kt:26, `BadRequest` at BadRequest.kt:27). All others retry.
3. `toString` format is `"Error: <SimpleClassName> <scope> <detail>"` (JibriError.kt:26). Log-only, but it appears in operator output.
4. The error travels inside `ComponentState.Error` through the status pipeline; `JibriStatusManager` aggregates health per component (jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt:72-83), so a SYSTEM-scoped error surfaces as unhealthy overall.
5. Wire-visible consumer: the XMPP failure IQ sets `shouldRetry` from `error.shouldRetry()` (XmppApi.kt:361) and HTTP start failures attach `shouldRetry` to the session status (HttpApi.kt:163-169).

## Rust design

One enum, no class hierarchy.

- `enum JibriError { FfmpegFailedToStart, FfmpegUnexpectedSignal(String), BadRtmpUrl(String), BrokenPipe(String), QuitUnexpectedly(String), BadRequest { detail: String }, /* more as records land */ }`.
- `fn scope(&self) -> ErrorScope` and `fn should_retry(&self) -> bool` as per-variant tables reproducing fact 2. `detail()` returns the carried string.
- `ErrorScope` is a two-value enum with the fact 1 semantics documented on it.
- Extending the enum as new subtypes are recorded replaces Kotlin's open inheritance; the compiler then enforces that every variant answers scope and retry, which is safer than a default true.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. One allocation per error occurrence, off any hot path.

## Tests and fixtures

No upstream test targets this file. Acceptance checks: each variant returns its documented scope and retry value; `toString` parity is not required, but the scope/retry values are (they reach the failure IQ, fact 5). Fixtures: none needed beyond the ffmpeg-output set of the state machine record.

## Open questions

1. The full set of `JibriError` subtypes outside capture/ffmpeg, error/, and selenium/ is unverified. Resolve by grepping reference/jibri for `: JibriError(` when the remaining recorder records are written. blocked: grepping reference/jibri for `: jibrierror(` when the remaining recorder records are written — not answerable statically in this pass

## 