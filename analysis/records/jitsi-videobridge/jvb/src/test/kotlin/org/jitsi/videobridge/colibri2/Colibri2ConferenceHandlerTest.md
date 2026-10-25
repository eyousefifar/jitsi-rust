---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt
lang: kt
loc: 80
kind: test
priority: 2
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["conference-modify@jitsi:colibri2", "colibri2-error", relay]
rust_crates: [mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceColibriQueueTest.kt]]"
---
## Purpose

Covers one colibri2 edge case: adding relay remote endpoints to a conference that expires mid-handling.

## In the system

Runs with `videobridge.relay.enabled=true` config (set in the context); complements ConferenceColibriQueueTest which covers local endpoints.

## Behavior notes

1. When the conference expires while adding a relay's remote endpoints, the response is an error IQ with `item_not_found` and a `Colibri2Error` of reason `CONFERENCE_NOT_FOUND` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt:39-72).
2. The handler must roll back: the endpoints it already added to the relay are removed (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandlerTest.kt:74-78).
1. Structure (citation-gate pass, grep-verified): the file declares `Colibri2ConferenceHandlerTest` (Colibri2ConferenceHandlerTest.kt:36).

## Rust design

Port as `crates/bridge/tests/colibri2_handler_relay_expiry_test.rs`: build a conference-modify IQ with relay endpoints, expire the conference mid-handler (drop guard or explicit expire call), assert the error IQ and relay state rollback.

## Performance opportunities

none applies — error-path correctness test.

## Tests and fixtures

Port as-is; the IQ builders are shared with the queue test port.

## Open questions

none
