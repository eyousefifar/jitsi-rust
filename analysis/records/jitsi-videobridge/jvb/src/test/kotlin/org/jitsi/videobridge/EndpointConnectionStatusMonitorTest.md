---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt
lang: kt
loc: 230
kind: test
priority: 2
target: bridge
subsystem: control.endpoint-status
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["EndpointConnectionStatus@jitsi:colibri2", "visitor"]
rust_crates: [tokio, mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitor.kt]]"
---

## Purpose

Pins `EndpointConnectionStatusMonitor`: activity-driven status transitions and the `EndpointConnectionStatusMessage` broadcasts, including visitor-endpoint suppression.

## In the system

Uses a `FakeScheduledExecutorService` and records `sendMessage`/`broadcastMessage`/`sendToRelays` calls on mock endpoints. Tests drive endpoint activity/timeout then run the fake clock.

## Behavior notes

1. With no endpoint activity reported, no messages are broadcast or sent (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt:101-103).
2. Inactivity of non-visitor local endpoints fires one broadcast per endpoint with `active == "false"` and `sendToRelays == true`, but no direct `sendMessage` calls (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt:112-124).
3. Activity re-fires broadcast events with `active == "true"` for the local endpoints (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/EndpointConnectionStatusMonitorTest.kt:136-141).

## Rust design

Port as `crates/bridge/tests/endpoint_connection_status_monitor_test.rs`: inject a `MockClock`/tokio paused time, capture broadcasts via a channel, assert message fields and relay fan-out exactly.

## Performance opportunities

none applies — timing/state-machine test.

## Tests and fixtures

Port fully; vector is the broadcast payload shape (endpoint id, active flag, relay flag).

## Open questions

none
