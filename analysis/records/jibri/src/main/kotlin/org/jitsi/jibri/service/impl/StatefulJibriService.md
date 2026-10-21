---
id: jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt
lang: kt
loc: 49
kind: source
priority: 1
target: recorder
subsystem: service.state
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/NotifyingStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/JibriServiceStateMachine.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
---

## Purpose

Base class that attaches a `JibriServiceStateMachine` to a service and funnels every subcomponent's `ComponentState` into it (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StatefulJibriService.kt:26-28, 43-48). All three real services extend it.

## In the system

The three constructors are `FileRecordingJibriService`, `StreamingJibriService`, and `SipGatewayJibriService`; they call `registerSubComponent` for "Selenium"/"Ffmpeg Capturer"/"Pjsua" (FileRecordingJibriService.kt:168-169, StreamingJibriService.kt:113-114, SipGatewayJibriService.kt:123-124). Each transition is published to `JibriManager`, which stops the service on Error or Finished (JibriManager.kt:267-282). The state machine event mapping is `toJibriServiceEvent` (JibriServiceStateMachine.md).

## Behavior notes

1. The constructor wires `stateMachine.onStateTransition` to log and republish each change (StatefulJibriService.kt:34-41). The service itself is a `StatusPublisher<ComponentState>` through `JibriService`.
2. `registerSubComponent` registers the component id on the machine, then adds a status handler that translates the subcomponent state into a service event and transitions the machine (lines 43-48). Subcomponent ids must be unique per service.
3. The machine fan-in is the only merge point: selenium, ffmpeg, and pjsua states all become service-level states through one path (fact 2). Details and the event table live in the `JibriServiceStateMachine` record.

## Rust design

Replace Kotlin inheritance with composition: `struct StatefulService { name: String, machine: ServiceStateMachine, logger }` owned by each service impl, or a shared `fn make_state_forwarder(machine: &Machine, id: &str, events: mpsc::Receiver<ComponentState>)` task. The three services feed their subcomponent state receivers into one per-service task that applies `to_jibri_service_event` and drives the machine; the machine's transition callback sends to the manager channel. This removes the implicit thread-safety of the synchronized machine: one task per service owns the machine, so transitions stay ordered without a lock. Port `JibriServiceStateMachine` first; this file is thin glue over it.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | A handful of state events per session; no data path. Checklist items 1-5 do not apply |

## Tests and fixtures

No direct upstream test for this class; `tests_to_port` is empty for that reason. Coverage comes indirectly through `FileRecordingJibriServiceTest` and `SipGatewayJibriServiceTest`, which assert the published service states after subcomponent errors. The Rust tests drive a fake `ComponentState` stream through the forwarder and assert the machine events; no fixture needed.

## Open questions

none
