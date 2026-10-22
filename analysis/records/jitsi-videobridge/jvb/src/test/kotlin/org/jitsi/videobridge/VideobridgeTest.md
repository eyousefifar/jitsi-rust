---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt
lang: kt
loc: 100
kind: test
priority: 2
target: bridge
subsystem: control.bridge
status: done
decision: port
risk: low
requirements: []
touchpoints: ["debug-state", "graceful-shutdown"]
rust_crates: [tokio, mockall, serde_json]
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.md]]"
---

## Purpose

Tests `Videobridge` debug-state JSON validity and the full graceful-shutdown state machine against a fake scheduled executor.

## In the system

Constructs a real `Videobridge` with a mocked `ShutdownServiceImpl` and a `FakeScheduledExecutorService` swapped into `TaskPools.SCHEDULED_POOL`. Metrics are reset per test.

## Behavior notes

1. `getDebugState` produces parseable JSON in every `DebugStateMode` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt:54-58).
2. With `videobridge.shutdown.graceful-shutdown-min-participants=10` and 15 local endpoints, `shutdown(true)` sets state `GRACEFUL_SHUTDOWN` and `isInGracefulShutdown` but does not call `beginShutdown()` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt:61-71).
3. Dropping participants below the threshold moves to `SHUTTING_DOWN`, and after `shuttingDownDelay` elapses on the fake clock `beginShutdown()` is called exactly once (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt:72-78).
4. If the graceful period (`gracefulShutdownMaxDuration`) expires first, state still moves to `SHUTTING_DOWN` and then shutdown fires after `shuttingDownDelay` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/VideobridgeTest.kt:79-90).

## Rust design

Port as `crates/bridge/tests/videobridge_test.rs` with a `MockShutdownService` and a tokio `start_paused` clock standing in for the fake executor. The config string at line 61 is the fixture.

## Performance opportunities

none applies — state-machine test.

## Tests and fixtures

Port fully. Vector: the config key `videobridge.shutdown.graceful-shutdown-min-participants` and the two delay-driven transitions.

## Open questions

none
