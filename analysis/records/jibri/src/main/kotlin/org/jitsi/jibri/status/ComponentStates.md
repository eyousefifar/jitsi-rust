---
id: jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt
lang: kt
loc: 47
kind: source
priority: 1
target: recorder
subsystem: recorder.status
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt]]"
---
## Purpose

The per-component lifecycle state, `ComponentState` (StartingUp, Running, Error, Finished), plus `ErrorScope` (SESSION, SYSTEM), the severity split of `JibriError` (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt:21-47). This is the currency every jibri component publishes.

## In the system

Every component machine publishes `ComponentState` through `StatusPublisher`: the service state machine ([jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]), the selenium machine ([jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]), the ffmpeg machine ([jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]), and `PjsuaClient` (jibri:src/main/kotlin/org/jitsi/jibri/sipgateway/pjsua/PjsuaClient.kt:79-90). `JibriManager` subscribes and turns them into busy/health updates (jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt). `ComponentState.Error` wraps any `JibriError` ([jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt]).

## Behavior notes

1. Four states only: StartingUp, Running, Error(JibriError), Finished; each with a fixed `toString` ("Starting up", "Running", the error's string, "Finished") (jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt:22-33).
2. `Error.toString` delegates to `JibriError.toString`, so logs show `"Error: <Type> <scope> <detail>"` (ComponentStates.kt:28-30; jibri:src/main/kotlin/org/jitsi/jibri/error/JibriError.kt:26).
3. `ErrorScope.SESSION`: only the current session is affected, jibri stays healthy. `ErrorScope.SYSTEM`: unrecoverable, jibri becomes unhealthy (ComponentStates.kt:36-47). This matches the wave-13 error records' cites (JibriError.md facts 1-2).
4. The scope alone does not change health here; `JibriManager` interprets an Error state and reports `ComponentHealthStatus` up to `Main` (jibri:src/main/kotlin/org/jitsi/jibri/Main.kt:65-67). Unverified at exactly which line JibriManager maps scope to health; see that record.

## Rust design

`enum ComponentState { StartingUp, Running, Error(JibriError), Finished }` sharing the `JibriError` enum from the error record. `enum ErrorScope { Session, System }` with `scope()` and `should_retry()` answered per variant (see the error record's design). Keep the four-state alphabet exact: state machines' transitions and the API layer match on it. No `toString` parity needed; keep the strings as `Display` for log familiarity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|

None applies. Enum values published a few times per session.

## Tests and fixtures

No upstream test targets this file; the state machines' suites cover it transitively. Acceptance: Error-state construction from each error family keeps scope and retry (facts 2-3); bind to the JibriError port's tests. Fixtures: none.

## Open questions

1. Fact 4: the exact `JibriManager` line mapping `ErrorScope` to reported health. Resolve by finishing the JibriManager record's stop-flow pass. blocked: finishing the jibrimanager record's stop-flow pass — not answerable statically in this pass

## 