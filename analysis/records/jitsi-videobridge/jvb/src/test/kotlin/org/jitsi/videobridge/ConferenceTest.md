---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTest.kt
lang: kt
loc: 69
kind: test
priority: 2
target: bridge
subsystem: control.conference
status: done
decision: port
risk: low
requirements: []
touchpoints: ["colibri2"]
rust_crates: [serde_json, mockall]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Conference.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---

## Purpose

High-level smoke test for `Conference`: local endpoint creation, relay creation, and debug-state JSON validity. Uses a relaxed mock `Videobridge`.

## In the system

Extends the `ConfigTest` base spec. It is the only direct construction test of `Conference` with a fake videobridge; Endpoint behavior itself is exercised indirectly.

## Behavior notes

1. A fresh conference reports `endpointCount == 0`; after `createLocalEndpoint("abcdabcd", ...)` it is 1 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTest.kt:40-43).
2. `getDebugState` output must parse as JSON for every `DebugStateMode` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTest.kt:44-46).
3. `hasRelays()` is false until `createRelay("relay-id", "mesh-id", true, true)`, then true; debug state again valid in all modes (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTest.kt:55-60).
4. Tests always `expire()` in `finally` so periodic tasks (bandwidth allocation) do not leak into other specs (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/ConferenceTest.kt:35-36,47-49).

## Rust design

Port as `crates/bridge/tests/conference_test.rs`. Construct `Conference` against a mocked `Videobridge` trait object; assert endpoint/relay counters; validate debug state with `serde_json::from_value` per mode. Keep the `expire()` teardown via a guard struct.

## Performance opportunities

none applies — test harness code; not on any packet or message data path.

## Tests and fixtures

Port this file as-is. No external fixtures; the debug-state JSON shape is asserted structurally only.

## Open questions

none
