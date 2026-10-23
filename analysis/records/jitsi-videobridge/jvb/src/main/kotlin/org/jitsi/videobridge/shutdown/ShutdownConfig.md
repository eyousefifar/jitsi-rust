---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownConfig.kt
lang: kt
loc: 40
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
---
## Purpose

The three graceful-shutdown config values: maximum graceful-shutdown duration, the
participant count below which shutdown proceeds, and the delay before the final shutdown.

## In the system

Read only by `ShutdownManager`
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownManager.kt:57-70,84-88,97-107)
via the companion singleton (ShutdownConfig.kt:36-39).

## Behavior notes

1. Keys: `videobridge.shutdown.graceful-shutdown-max-duration`,
   `videobridge.shutdown.graceful-shutdown-min-participants`,
   `videobridge.shutdown.shutting-down-delay`
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownConfig.kt:26-34).

## Rust design

Fold into the bridge config struct under a `shutdown` section with the same three keys and
default semantics (durations parse from the config crate). No separate type needed.

## Performance opportunities

none applies — static config values.

## Tests and fixtures

No upstream test targets this file; the values' effects are covered by ShutdownManager
behavior. `tests_to_port` empty; decision `port` reason: config plumbing verified by the
manager port.

## Open questions

- none
