---
id: jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/TaskPools.java
repo: jitsi-videobridge
path: jvb/src/main/java/org/jitsi/videobridge/util/TaskPools.java
lang: java
loc: 90
kind: source
priority: 2
target: bridge
subsystem: control.bootstrap
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/shutdown/ShutdownManager.kt]]"
---
## Purpose

The three shared JVM thread pools: an unbounded cached IO pool, a fixed CPU pool sized to
the core count, and a single-thread scheduled pool. Most components use them.

## In the system

`Main` shuts all three down last (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Main.kt:184-207).
Users include `JvbLoadManager` (JvbLoadManager.kt:54-56), `ShutdownManager`
(ShutdownManager.kt:61-70,100-107), `BandwidthAllocator`, `Endpoint`, `Relay`, and the
debug endpoint (rest/root/debug/Debug.java:390).

## Behavior notes

1. `IO_POOL` is a cached pool; `CPU_POOL` is fixed at `availableProcessors()`;
   `SCHEDULED_POOL` is a single-thread scheduler
   (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/TaskPools.java:32-46).
2. `CPU_POOL` carries the contract "tasks which block should NOT use this pool" (TaskPools.java:36-43).
3. `SCHEDULED_POOL` is a mutable static with `resetScheduledPool()`, so tests swap it (TaskPools.java:44-51).

## Rust design

Tokio replaces all three pools: IO on the multi-thread runtime, CPU work via
`spawn_blocking` only if profiles demand it, timers via `tokio::time`. Fact 2 becomes a
doc comment; fact 3 becomes injected paused time in tests.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One tokio runtime instead of three pools | Fewer threads and handoffs | low | Checklist 3: upstream pays thread handoffs per stage; tokio tasks remove them, keeping per-endpoint order (R-mx-006). At 10x the fixed CPU pool is the bottleneck; size workers at deploy time |

## Tests and fixtures

No upstream test; `tests_to_port` empty. Decision `port` reason: the runtime replaces it
wholesale, verified by every ported test that schedules through it.

## Open questions

- none
