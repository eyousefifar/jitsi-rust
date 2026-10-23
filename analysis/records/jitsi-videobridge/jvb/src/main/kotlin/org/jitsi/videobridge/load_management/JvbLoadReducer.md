---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadReducer.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadReducer.kt
lang: kt
loc: 43
kind: source
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: ["last-n"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/LastNReducer.kt]]"
---
## Purpose

The load-reducer interface: how the bridge acts on overload. `LastNReducer` is the only
implementation. Defines the reduce, recover, and impact-time contract.

## In the system

`JvbLoadManager` calls `reduceLoad()`, `recover()`, `impactTime()`, and `getStats()`
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:69-80,87-104,110-117).
Config base: `videobridge.load-management.load-reducers` (JvbLoadReducer.kt:41).

## Behavior notes

1. Contract: `reduceLoad()` acts on overload; `recover()` returns true when it actually ran
   (false when nothing needed undoing); `impactTime()` is the wait before another reduce or
   recover may run (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadReducer.kt:22-38).

## Rust design

Port as a trait `LoadReducer` with `reduce_load(&mut self)`, `recover(&mut self) -> bool`,
`impact_time(&self) -> Duration`, and a stats method. The manager holds
`Option<Box<dyn LoadReducer>>`. Same call sites as upstream, so the debounce semantics stay
identical.

## Performance opportunities

none applies — interface declaration only.

## Tests and fixtures

No upstream test for the interface. `tests_to_port` empty; behavior is covered by the
ported `JvbLoadManagerTest` (uses a recording reducer) and `LastNReducerTest`.

## Open questions

- none
