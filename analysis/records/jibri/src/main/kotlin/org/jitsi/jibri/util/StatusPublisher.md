---
id: jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt
repo: jibri
path: src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt
lang: kt
loc: 56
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
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessStatePublisher.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/ProcessWrapper.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/JibriSubprocess.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/status/JibriStatusManager.kt]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
---
## Purpose

`StatusPublisher<T>` is jibri's synchronous pub/sub base class. Components extend it and call `publishStatus`; subscribers register handlers that run in registration order (jibri:src/main/kotlin/org/jitsi/jibri/util/StatusPublisher.kt:22-28).

## In the system

Subclasses: `JibriStatusManager : StatusPublisher<JibriStatus>` (JibriStatusManager.kt:70), `JibriManager : StatusPublisher<Any>` (JibriManager.kt:93), `JibriService` (JibriService.kt:60), `JibriSelenium` (JibriSelenium.kt:182), `SipClient` (SipClient.kt:74), `FfmpegCapturer` (FfmpegCapturer.kt:56). `StatefulJibriService` wires sub-component publishers together (StatefulJibriService.kt:43). `whenever(...)` hooks build on its temporary handlers ([jibri:src/main/kotlin/org/jitsi/jibri/util/StateUtils.kt]).

## Behavior notes

1. Handlers live in a `CopyOnWriteArrayList` of `(T) -> Boolean` predicates (StatusPublisher.kt:30).
2. `addStatusHandler` wraps the lambda to always return `true`, so it stays registered (StatusPublisher.kt:36-41).
3. `addTemporaryHandler` stores the raw predicate; returning `false` removes it (StatusPublisher.kt:43-45).
4. `publishStatus` runs all handlers synchronously on the calling thread, then `retainAll` drops the ones that returned `false` (StatusPublisher.kt:49-55).
5. A handler that throws aborts the sweep: `retainAll` evaluates the predicate per element in order, so later handlers never run and the exception reaches the publishing code (StatusPublisher.kt:52-55; JDK `Collection.retainAll` semantics).
6. Handlers observe events, not state: there is no replay of the last value at subscribe time (StatusPublisher.kt:36-45).

## Rust design

Do not port the class. Replace it with one `tokio::sync::watch::Sender<T>` per publishing component plus explicit subscriber tasks. `watch` gives the last-value replay (fact 6 changes deliberately: new subscribers see the current state, which is what every real consumer wants). Ordering across multiple subscribers (fact 4) becomes explicit task spawn order in the composition root, since no consumer depends on strict inter-handler ordering. Fact 5's abort-the-sweep hazard disappears: each subscriber task isolates its own errors. `ComponentState` and `JibriStatus` payloads stay as in their own records.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Fan-out of a few handlers on state changes (per session, not per packet). Checklist item 5: at 10x, the cost is the subscribers' bodies (webhooks, metrics), not this dispatch |

## Tests and fixtures

No dedicated upstream test; behavior is covered through `JibriStatusManager` and service tests. `decision: port` carries this written reason (docs/11 section 3.1 rule 2): the port is a `watch` channel plus a helper, and its acceptance rides on the status-flow integration test in the `Main` and `JibriStatusManager` records.

## Open questions

1. Whether the webhook status handler (Main.kt:80-82) blocking inside `publishStatus` ever delayed a real XMPP presence update upstream; a second pass over `JibriStatusManager` timing would answer it. Resolved for the port by making fan-out async (see the WebhookClient record). blocked: not answerable from the corpus; needs port-time verification

## 