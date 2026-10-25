---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt
lang: kt
loc: 111
kind: source
priority: 1
target: recorder
subsystem: recorder.service
status: done
decision: port
risk: medium
requirements: [R-fc-009]
touchpoints: ["jibri@http://jitsi.org/protocol/jibri"]
rust_crates: [tokio, tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: ["recorder/state-transitions/"]
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt]]"
---
## Purpose

Computes a service's overall `ComponentState` as a function of its subcomponents' states (jibri:.../service/JibriServiceStateMachine.kt:39-44). Subcomponents are `JibriSelenium` and the capturer (or the SIP client). Their status updates drive this machine; the machine publishes the service state.

## In the system

`StatefulJibriService` owns one machine, registers subcomponents by id, and forwards each subcomponent's status through `toJibriServiceEvent` (jibri:.../service/impl/StatefulJibriService.kt:26-48). `FileRecordingJibriService` and `StreamingJibriService` register `JibriSelenium` ("Selenium", JibriSelenium.kt:447) and `FfmpegCapturer` ("Ffmpeg Capturer", FfmpegCapturer.kt:63) at FileRecordingJibriService.kt:168-169 and StreamingJibriService.kt:113-114; `SipGatewayJibriService` registers the PjsuaClient instead (SipGatewayJibriService.kt:123-124). Every state change is published to `JibriManager`, which stops the service on Error/Finished (JibriManager.kt:267-282).

## Behavior notes

1. Events wrap a component id and the subcomponent's new state: `SubComponent{StartingUp,Running,Error,Finished}` (JibriServiceStateMachine.kt:23-28); `toJibriServiceEvent` maps each `ComponentState` variant (lines 30-35).
2. Initial state is `StartingUp` (line 46).
3. In `StartingUp`: an error moves to `Error`; finished moves to `Finished`; running moves to `Running` only when every registered subcomponent is `Running`, else the state holds; starting-up is a no-op (lines 48-68).
4. In `Running`: error moves to `Error`, finished moves to `Finished` (lines 70-79). A subcomponent going back to StartingUp/Running has no rule, so the tinder machine treats it as an invalid transition.
5. `Error` and `Finished` are terminal: any event is ignored (lines 81-91).
6. `onTransition` throws on an invalid transition and notifies handlers only when the state class actually changes (lines 93-100).
7. `registerSubComponent` seeds `StartingUp` per component id; the TODO admits the assumption (lines 105-108). The id-keyed map is the "all running" check's data (line 59).
8. Concurrency: callbacks arrive on caller threads. `JibriSelenium` submits its transitions on the io pool (JibriSelenium.kt:245-249) and `StatusPublisher` notifies handlers synchronously on the publishing thread (StatusPublisher.kt:46-55). Nothing in this class synchronizes the map or the machine, so simultaneous updates from two subcomponents can race (whether the tinder `StateMachine` is internally thread-safe is unverified).

## Rust design

In `crates/recorder`: `enum ComponentState { StartingUp, Running, Error(JibriError), Finished }` (shared with the status module), `enum JibriServiceEvent { SubComponent(String, ComponentState) }` collapsed to one variant pair, and a pure function:

`fn transition(state: &ComponentState, sub_states: &mut HashMap<String, ComponentState>, event: JibriServiceEvent) -> Option<ComponentState>` implementing facts 3-6, returning `None` for ignored events (fact 5) and an internal error for invalid ones instead of a panic.

Ownership removes the race from fact 8: one service task owns the machine; subcomponent status arrives as messages on a `tokio::mpsc` channel, and the task applies transitions in arrival order. The notify-only-on-class-change rule (fact 6) is preserved so `JibriManager` sees exactly the upstream transition sequence (docs/10#2 S3 pattern: channel handoff instead of shared mutable state).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-owner task + mpsc instead of synchronized callbacks | Removes the race and any locking per status update | low | Checklist item 3 (docs/10#5): per-update locking moves off the path; a session has few updates, so gain is correctness-first, not speed |

No section 2/3/4 technique applies further: this is control-plane logic with a handful of events per session.

## Tests and fixtures

No dedicated upstream test exists for this class (grep of `src/test` found only `SeleniumStateMachineTest` and `JibriManagerTest`, which cover neighbors); `tests_to_port` is empty for that reason. The Rust port gets a table-driven unit test over facts 3-6, plus a fixture directory `recorder/state-transitions/` recording the observed sequences: selenium running -> ffmpeg running -> running; ffmpeg error -> error; event after terminal -> ignored. Fixture is the risk gate.

## Open questions

1. Whether the tinder `StateMachine` internally serializes `transition()`; if it does not, upstream has a latent race which the Rust port fixes by ownership. Resolve by reading the `com.tinder.StateMachine` source. Currently unverified. blocked: reading the `com — not answerable statically in this pass
2. Whether an invalid transition (fact 4) ever fires in practice, e.g. a subcomponent reporting Running after Finished. Resolve by instrumenting a stock jibri run; the port should log loudly if it happens. blocked: instrumenting a stock jibri run; the port should log loudly if it happens — not answerable statically in this pass

## 