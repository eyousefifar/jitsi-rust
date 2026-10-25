---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt
lang: kt
loc: 61
kind: source
priority: 1
target: recorder
subsystem: recorder.util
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/SipGatewayJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/StreamingJibriService.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/ComponentStates.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt]]"
---
## Purpose

`StateUtils` defines `whenever(statusPublisher).transitionsTo(state) { ... }`: a one-shot hook that runs a block the first time a component's status reaches a given `ComponentState` (jibri:src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt:22-30).

## In the system

Services use it to sequence startup: the capture chain starts only after Selenium reaches `Running` (jibri:src/main/kotlin/org/jitsi/jibri/service/impl/FileRecordingJibriService.kt:199; SipGatewayJibriService.kt:149, 154; StreamingJibriService.kt:127). It is a thin layer over `StatusPublisher.addTemporaryHandler` ([jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt]).

## Behavior notes

1. `transitionsTo` registers a temporary handler. On the first matching state it runs the block and returns `false`, which removes the handler from the publisher (StateUtils.kt:35-43; removal in StatusPublisher.kt:52-55).
2. `transitionsToError` matches any `ComponentState.Error` instance instead of one value, because the error state carries a per-error object (StateUtils.kt:45-57; state model in ComponentStates.kt:22-29).
3. No replay: if the desired state was already published before registration, the hook never fires. Handlers only observe later `publishStatus` calls (StateUtils.kt:35-43; StatusPublisher.kt:49-55).
4. The block runs synchronously on the thread that publishes the state (StateUtils.kt:37-39; StatusPublisher.kt:49-51).

## Rust design

Do not port the class as written. `ComponentState` becomes an enum (`StartingUp`, `Running`, `Error(JibriError)`, `Finished`) (ComponentStates.kt:22-29). Component status becomes a `tokio::sync::watch` channel per component; `transitionsTo` becomes `wait_for_state(desired)` on a cloned receiver, and `transitionsToError` a predicate loop over `watch::changed()`. This removes fact 3's trap, because a watch clone replays the current value at subscribe time. The block runs on the awaiting task, not the publisher's thread. That change is safe: startup sequencing only needs ordering of the hook body after the state change, not thread identity.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One hook per service start; not on any data path. Checklist item 5: nothing measurable at 10x |

## Tests and fixtures

No dedicated upstream test (`tests_to_port` empty). The logic is four lines and is exercised through the service startup flows. `decision: port` carries this written reason in place of tests (docs/11 section 3.1 rule 2). Acceptance: the ported `FileRecordingJibriService` startup test must still wait for Selenium `Running` before capture starts.

## Open questions

1. No recorder requirement registry exists yet (docs 02-07 define no `R-rr-*`). Set `requirements` when it is written. blocked: not answerable from the corpus; needs port-time verification

## 