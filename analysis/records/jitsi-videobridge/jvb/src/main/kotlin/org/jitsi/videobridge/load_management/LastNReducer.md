---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/LastNReducer.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/LastNReducer.kt
lang: kt
loc: 130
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
tests_to_port:
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/LastNReducerTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadReducer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt]]"
---
## Purpose

The bridge-wide load reducer. On overload it lowers the global Last-N from the largest
source count any endpoint receives. On recovery it raises the Last-N stepwise.

## In the system

Built by `JvbLoadManager.create` over the conference list and `jvbLastNSingleton`
(jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:145-147).
Config keys under `...load-reducers.last-n.*` (LastNReducer.kt:44-62).

## Behavior notes

1. It takes the max `numForwardedSources()` over all local endpoints; `Endpoint` delegates
   to its `BitrateController` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/LastNReducer.kt:68-75;
   jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:894).
2. `reduceLoad` sets `jvbLastN = max(minLastN, floor(maxForwardedEps * reductionScale))`;
   no forwarded endpoints means no action (LastNReducer.kt:77-92).
3. `recover` returns false when no limit is set (-1); else it sets
   `max(currLastN + 1, floor(currLastN * recoverScale))` (at least +1), and removes the
   limit entirely at `maxEnforcedLastN` (LastNReducer.kt:94-114).

## Rust design

Port as a `LastNReducer` on the `LoadReducer` trait, over a shared last-n handle plus the
five config fields. Keep the integer math of facts 2-3 exact; it is client-visible.

## Performance opportunities

none applies — runs at most once per 10 s tick, off the packet path.

## Tests and fixtures

Port `LastNReducerTest.kt` (reduce and stepwise recovery vectors). Fixture: none.

## Open questions

- none
