---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketServiceSupplier.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketServiceSupplier.kt
lang: kt
loc: 34
kind: source
priority: 0
target: bridge
subsystem: control.colibri2
status: done
decision: port
risk: low
requirements: [R-mx-005]
touchpoints: [colibri-ws, colibri-relay-ws]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketServiceSupplier.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketService.kt]]"
---

## Purpose

A set-once global holder for the (optional) `ColibriWebSocketService`. It decouples transport-description code from server startup order: the service may not exist when websockets are disabled or before the public HTTP server starts (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/websocket/ColibriWebSocketServiceSupplier.kt:22-29).

## In the system

`Main` is the only producer: it calls `setColibriWebSocketService` when the public HTTP server is enabled (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:131-132). Consumers are `Endpoint.describeTransport` (jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:826) and `Relay.describeTransport` (jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:560); both treat `get() == null` as "advertise no WebSocket" (R-mx-005 degraded mode).

## Behavior notes

1. The setter is write-once: `compareAndSet(null, value)`, so a second registration is silently ignored (ColibriWebSocketServiceSupplier.kt:25-27).
2. The module exposes one global instance plus a `singleton()` accessor (ColibriWebSocketServiceSupplier.kt:32-34).

## Rust design

Drop the global. The Rust bridge state owns `websocket_service: OnceLock<Arc<ColibriWebSocketService>>` next to the router; endpoints and relays receive a handle at construction. `OnceLock::set` preserves the write-once semantics of fact 1 and returns an error the caller can log. This removes the static mutable singleton without changing any observable behavior.

## Performance opportunities

None applies. One atomic read per transport describe; no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream test targets this file (verified by search of `jvb/src/test`). A Rust unit test asserts write-once behavior and the null path.

## Open questions

None.
