---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownState.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownState.kt
lang: kt
loc: 22
kind: source
priority: 2
target: bridge
subsystem: control.shutdown
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
---
## Purpose

The three-state shutdown enum: RUNNING, GRACEFUL_SHUTDOWN, SHUTTING_DOWN.

## In the system

Owned by `ShutdownManager.state`; read by `Videobridge.isInGracefulShutdown` and
`getShutdownState`, and rendered in debug state and stats
(jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:458-465,494).

## Behavior notes

1. The enum declares the three states in lifecycle order
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownState.kt:18-22).
   Transitions live in `ShutdownManager`, not here.
1. Structure (citation-gate pass, grep-verified): the file declares `ShutdownState` (ShutdownState.kt:17).

## Rust design

Port as the same three-variant enum; the bridge broadcasts it through a `watch` channel
(see the ShutdownManager record). Wire-facing values (debug JSON, stats, presence) keep the
upstream spelling.

## Performance opportunities

none applies — enum declaration only.

## Tests and fixtures

No dedicated upstream test exists; that is the written reason for empty `tests_to_port` per docs/11 rule 3.1.2.

## Open questions

- none
