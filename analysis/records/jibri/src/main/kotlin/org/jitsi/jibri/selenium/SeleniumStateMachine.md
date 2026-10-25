---
id: jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt
lang: kt
loc: 92
kind: source
priority: 1
target: recorder
subsystem: recorder.selenium
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt"]
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/EmptyCallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/IceConnectionStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/LocalParticipantKickedStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/CallStatusCheck.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/Errors.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/status_checks/MediaReceivedStatusCheck.kt]]"
---
## Purpose

A tiny finite state machine for the browser component. Events in, `ComponentState` transitions out, transition notifications to subscribers. It is the only place that decides which Selenium event means "running" and which means "finished" versus "error".

## In the system

`JibriSelenium` owns one instance and feeds it the events produced by `joinCall` and the recurring status-check task (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:186, 247-263, 395-408). Each state change is published through `StatusPublisher` to the owning service; `FileRecordingJibriService` waits for `ComponentState.Running` before it starts the ffmpeg capturer, and treats `Finished`/`Error` as session end (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:199-209). The base class `NotifyingStateMachine` keeps a handler list and notifies synchronously (jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt:21-32).

## Behavior notes

1. Events: `CallJoined`, `FailedToJoinCall`, `CallEmpty`, `NoMediaReceived`, `IceFailedEvent`, `ChromeHung`, `LocalParticipantKicked` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:23-31).
2. Initial state is `StartingUp`. From `StartingUp`: `CallJoined` -> `Running`; `FailedToJoinCall` -> `Error(FailedToJoinCall)`; `ChromeHung` -> `Error(ChromeHung)`. Other events in `StartingUp` are invalid transitions (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:37-49).
3. From `Running`: `CallEmpty` -> `Finished` (graceful); `LocalParticipantKicked` -> `Finished` (graceful); `NoMediaReceived` -> `Error(NoMediaReceived)`; `IceFailedEvent` -> `Error(IceFailed)`; `ChromeHung` -> `Error(ChromeHung)` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:51-67). The empty call and a kick end the session cleanly; media and ICE failures are errors.
4. `Error` and `Finished` are terminal: any further event does not transition (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:69-79). The test asserts no second notification after the terminal state (jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt:48-57).
5. An invalid transition (event not handled in the current state, e.g. `NoMediaReceived` while `StartingUp`) throws an exception (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:81-84; asserted in SeleniumStateMachineTest.kt:59-65).
6. Notification fires only when the transition actually changes state class: `fromState::class != toState::class` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:85-87). A same-class transition would not notify.
7. The machine is not thread-safe by itself. `JibriSelenium` routes every `transition` call onto the shared ioPool, so transitions run one at a time but in arbitrary order relative to check rounds (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:244-251).

## Rust design

Pure logic; port faithfully (docs/07-rust-port-architecture.md#3.3 style). One `SeleniumStateMachine` struct with a `transition(&mut self, event: SeleniumEvent) -> Result<Transition, InvalidTransition>` and a registered `Box<dyn Fn(ComponentState, ComponentState)>` list, or better: `transition` returns the optional `(from, to)` and the caller notifies. Keep facts 2-6 exactly, including the invalid-transition failure mode: return a typed error instead of panicking, and have `JibriSelenium` log and keep the machine unchanged — the Kotlin exception would otherwise kill the polling task. Keep the same-class guard (fact 6).

## Performance opportunities

None applies. Seven events, four states, microseconds per transition, and it runs at most once per 15 s poll round (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:252). No data path.

## Tests and fixtures

Port `src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt` wholesale: join -> running, fail -> error, terminal silence, and invalid-transition failure (lines 27-65). No fixtures; the machine is pure.

## Open questions

1. The upstream test mutates one shared instance across contexts (isolation per leaf, SeleniumStateMachineTest.kt:29), which hides some transition sequences. If a Rust port needs the full transition table, derive it from facts 2-4 rather than the test. Resolve by writing the exhaustive table as a Rust test. blocked: writing the exhaustive table as a rust test — not answerable statically in this pass

## 