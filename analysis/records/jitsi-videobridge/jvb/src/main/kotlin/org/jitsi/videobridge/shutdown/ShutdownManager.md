---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownManager.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownManager.kt
lang: kt
loc: 109
kind: source
priority: 2
target: bridge
subsystem: control.shutdown
status: done
decision: port
risk: low
requirements: []
touchpoints: [prometheus-metrics]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownState.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
---
## Purpose

The graceful-shutdown state machine: RUNNING -> GRACEFUL_SHUTDOWN (new conferences
rejected, existing ones drain; presence advertises the state) -> SHUTTING_DOWN (fixed
delay) -> process shutdown.

## In the system

`Videobridge` constructs it with the process `ShutdownService` (the same service `Main`'s
signal handlers use) and queries drain/state from it
(jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:104,122,422-426,458-465,494).

## Behavior notes

1. Graceful request, only from RUNNING: sets GRACEFUL_SHUTDOWN, sets the `gracefulShutdown`
   metric, and schedules the SHUTTING_DOWN transition after `graceful-shutdown-max-duration`
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownManager.kt:53-73).
2. `maybeShutdown(count)`: only in GRACEFUL_SHUTDOWN and at or below
   `graceful-shutdown-min-participants`, it transitions early. Endpoint-count decreases
   feed it (ShutdownManager.kt:82-90; Videobridge.java:185-193).
3. `changeToShuttingDown` is idempotent; it sets the `shuttingDown` metric and schedules
   `shutdownService.beginShutdown()` after `shutting-down-delay` (ShutdownManager.kt:92-108).
4. A non-graceful request goes straight to SHUTTING_DOWN; the max-duration timer re-checks
   the state before acting (ShutdownManager.kt:61-76).

## Rust design

Port as a small actor: a `watch` channel broadcasting `ShutdownState` plus `tokio::time`
timers. `beginShutdown()` becomes the `CancellationToken` the signal handlers use (Main
record). Keep the state guards of facts 1 and 4.

## Performance opportunities

none applies — a few timers per process lifetime, no data path.

## Tests and fixtures

No upstream test; `tests_to_port` empty. Decision `port` reason: the port gets a
paused-time unit test for the transitions and idempotency guards.

## Open questions

- Whether jicofo depends on presence-advertising timing. Resolve in the presence port (docs/03).
