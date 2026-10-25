---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/debug/DebugTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/debug/DebugTest.kt
lang: kt
loc: 255
kind: test
priority: 2
target: bridge
subsystem: control.rest
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["colibri REST", "debug-features"]
rust_crates: [axum, tower, mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/debug/DebugTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---
## Purpose

Exercises the `/debug` REST routes: per-bridge, per-endpoint, and per-relay debug feature toggles (e.g. payload verification, PCAP dump), including invalid-feature and state-read paths.

## In the system

JerseyTest with a mocked conference "foo", endpoint "bar", relay "baz"; routes built over the `org.jitsi.videobridge.rest.root.debug` package (lines 94-95).

## Behavior notes

1. Bridge-level feature: POST `$BASE/features/jvb/{DebugFeatures.PAYLOAD_VERIFICATION}/true|false` toggles and reads back the state (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/rest/root/debug/DebugTest.kt:108-135).
2. Unknown feature names are rejected (routes with "blah"/"nonexistent" return errors, lines 126-135, 172-190).
3. Endpoint-level PCAP dump: enabling, reading `isFeatureEnabled`, and disabling round-trip through the endpoint mock (lines 144-167).
4. Relay-level feature routes behave symmetrically to endpoint routes (lines 199-217).
2. Structure (citation-gate pass, grep-verified): the file declares `DebugTest` (DebugTest.kt:49), `testAllResourcesAreBehindConfig` (DebugTest.kt:91).

## Rust design

Port as `crates/bridge/tests/rest_debug_features_test.rs`: axum router with mock conference/endpoint/relay trait objects; assert status codes and read-back values for each toggle route.

## Performance opportunities

none applies — admin API contract test.

## Tests and fixtures

Port as-is; route templates and feature enum names are the vectors.

## Open questions

none
