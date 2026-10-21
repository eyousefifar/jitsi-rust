---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/IqProcessingException.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/IqProcessingException.kt
lang: kt
kind: source
loc: 36
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-mx-009]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2Util.kt]]"
---

## Purpose

The internal exception taxonomy for Colibri2 IQ processing: a base `IqProcessingException` carrying a Smack stanza condition plus a message, and two subclasses, `UnknownEndpointException` (with the endpoint id) and `FeatureNotImplementedException`. These are the control-flow tokens `Colibri2ConferenceHandler` catches and converts to error IQs ([R-mx-009]).

## In the system

Only `Colibri2ConferenceHandler` throws and catches these types (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt:123-142, 189, 245, 414, 436). The catch block maps the condition to a stanza error via `Colibri2Util.kt`. No other file references them (internal visibility, IqProcessingException.kt:21, 28, 33).

## Behavior notes

1. Base class: `condition` (Smack `StanzaError.Condition`) plus a message; `toString` renders `"$condition $message"` (IqProcessingException.kt:21-26).
2. `UnknownEndpointException` carries `endpointId` and fixes the condition to `item_not_found` (IqProcessingException.kt:28-31). The handler's dedicated catch turns it into the two-extension error of Colibri2Util.kt:45-53.
3. `FeatureNotImplementedException` fixes the condition to `feature_not_implemented`; the handler logs the full request XML when it fires (IqProcessingException.kt:33-36; Colibri2ConferenceHandler.kt:130-132).

## Rust design

Not a class hierarchy. A Rust enum in the bridge control plane: `enum IqProcessingError { WithCondition { condition: StanzaCondition, message: String }, UnknownEndpoint { endpoint_id: String }, NotImplemented { message: String } }`. Propagate as `Result`; the single match at the handler boundary replaces the try/catch. The stanza-condition values must equal the ones upstream sends (docs/02-media-plane.md#8 item 8). Decision `port` without `tests_to_port`: the types have no dedicated upstream test; coverage comes from `Colibri2ConferenceHandlerTest.kt` listed in the handler record.

## Performance opportunities

None applies. Control-path error signaling only; no data path (docs/10-performance-playbook.md#5 item 6).

## Tests and fixtures

No dedicated upstream test exists. Behavior is exercised through `Colibri2ConferenceHandlerTest.kt` and the `colibri2/` fixtures listed in the handler record.

## Open questions

none
