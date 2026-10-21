---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt
lang: kt
loc: 33
kind: source
priority: 1
target: recorder
subsystem: recorder.util
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt]]"
---

## Purpose

Base class that gives a state machine a listener list for state transitions. Subclasses call `notify(from, to)` after a transition; interested parties register with `onStateTransition`.

## In the system

Three subclasses: `JibriServiceStateMachine` (jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt:44), `SeleniumStateMachine` (jibri:src/main/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachine.kt:35), and `FfmpegStatusStateMachine` (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegStatusStateMachine.kt:71). Registration happens at wiring time: `StatefulJibriService` hooks service state changes (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt:35), `JibriSelenium` hooks selenium changes (jibri:src/main/kotlin/org/jitsi/jibri/selenium/JibriSelenium.kt:222), `FfmpegCapturer` hooks ffmpeg changes (jibri:src/main/kotlin/org/jitsi/jibri/capture/ffmpeg/FfmpegCapturer.kt:107).

## Behavior notes

1. The handler list is a plain `mutableListOf`; no synchronization (jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt:22).
2. `notify` iterates the list in registration order and calls each handler synchronously, in the thread that drove the transition (NotifyingStateMachine.kt:24-28).
3. `onStateTransition` only appends. There is no removal, no dedup, no weak reference (NotifyingStateMachine.kt:30-32).
4. The base class does not filter self-transitions; filtering is the subclass's job. `FfmpegStatusStateMachine` notifies only when the from-state and to-state classes differ (FfmpegStatusStateMachine.kt:131-133).
5. All registrations in the tree happen during construction, so the unsynchronized list is safe in practice (fact 2 citations; each registration site listed under In the system).

## Rust design

Adapt, not port: replace the callback list with channels. Each Rust state machine owns a `tokio::sync::watch::channel<ComponentState>` (or broadcast, when several consumers each need every transition). `notify` becomes `watch::send`; `onStateTransition` becomes `watch::Receiver` clones handed out at wiring time. This matches the design already chosen in the FfmpegStatusStateMachine record and removes the synchronous-handler-recursion hazard (a handler that blocks stalls the whole machine upstream). Same-role, different-mechanism is why `decision: adapt`. The `ComponentState` type comes from the [jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt] port.

## Performance opportunities

None applies. One handler-list walk per transition. Event rate is per state change (a handful per recording), not a data path. The channel adaptation removes a wakeup hop as a side effect but needs no benchmark gate.

## Tests and fixtures

No direct upstream test. `SeleniumStateMachineTest.kt` exercises `onStateTransition` through a subclass (jibri:src/test/kotlin/org/jitsi/jibri/selenium/SeleniumStateMachineTest.kt:36); it is listed in that record. Coverage for the port: assert in the state-machine ports that every class-changing transition emits exactly one channel update, in order.

## Open questions

none.
