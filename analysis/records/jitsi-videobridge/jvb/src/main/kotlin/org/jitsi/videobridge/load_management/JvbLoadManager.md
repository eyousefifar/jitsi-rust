---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt
lang: kt
loc: 211
kind: source
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["last-n", "load-management", prometheus-metrics]
rust_crates: [tokio]
perf_items: 1
tests_to_port:
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/JvbLoadManagerTest.kt"
  - "jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/LastNReducerTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadMeasurement.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadReducer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/LastNReducer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateMeasurement.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuMeasurement.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/PacketRateLoadSampler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/CpuLoadSampler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/StealDetection.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/util/TaskPools.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
  - "[[jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/JvbLoadManagerTest.kt]]"
---
## Purpose

The bridge-wide load-management state machine. A periodic sampler produces load
measurements; when load crosses the overload threshold the manager runs its reducer, and
when load drops below the recovery threshold it runs recovery. An impact-time debounce
prevents reducer churn inside one reduction's effect window.

## In the system

`Videobridge`'s constructor creates it via `JvbLoadManager.create(this)` and stops it in
`stop()` (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java:110-116,471-473).
`create` picks the measurement type from config (`packet-rate` or `cpu-usage`) and wires a
`LastNReducer` when the reducer is enabled (JvbLoadManager.kt:145-167). The sampler runs
every 10 seconds on the global scheduled pool (fact 1). `Videobridge.getDebugState` and the
stats shim export its state and stress level (Videobridge.java:494-498;
VideobridgeStatisticsShim.kt:215). The subclass constructors self-start their samplers
(JvbLoadManager.kt:178-185,193-203).

## Behavior notes

1. `startSampler` schedules the sampler at a fixed 10-second rate on `TaskPools.SCHEDULED_POOL`;
   `stop()` cancels it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:54-61).
2. `loadUpdate` stores the measurement, then compares `load >= threshold` to set state
   OVERLOADED and run the reducer once; `load < recoveryThreshold` in the not-overloaded
   branch runs `recover()` once (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:63-106).
3. `canRunReducer` gates both reduce and recover: `now - lastReducerTime >= impactTime()`
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:119-124).
   A successful reduce or recover sets `lastReducerTime = now` (lines 74,92).
4. A load value between the recovery threshold and the load threshold changes state to
   NOT_OVERLOADED but runs nothing (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:82-104).
5. Stress level is `measurement / threshold`, 0.0 before any measurement
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:108).
6. Config: `average-participant-stress`, `load-measurement` type, `reducer-enabled`
   (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:131-140).
7. `PacketRateLoadManager` builds a `PacketRateLoadSampler` over the videobridge and updates
   the `stressLevel` metric after each measurement (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:171-186).
8. `CpuUsageLoadManager` wraps `CpuLoadSampler` output: when `detect-cpu-steal` is on and
   the platform is Linux, it adds `StealDetection.update()` to the CPU load before calling
   `loadUpdate` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:188-211).
9. The reducer is `LastNReducer({ videobridge.conferences }, jvbLastNSingleton)` — it lowers
   the bridge-wide Last-N (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:145-147;
   singleton at jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt:37).
10. `getStats` reports state, stress, `reducer_enabled`, and reducer stats as JSON
    (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/JvbLoadManager.kt:110-117).

## Rust design

Port as a `LoadManager<M: LoadMeasurement>` struct in `crates/bridge::load_management`,
driven by a `tokio::time::interval` task (10 s) instead of `TaskPools` (fact 1). The generic
measurement becomes an enum or trait with `load() -> f64` and `Div`-style stress; the two
samplers are separate tasks that send into the manager via a bounded `tokio::mpsc` channel
(docs/10 S3), keeping the manager single-owner and lock-free. Hysteresis state (facts 2-4)
is three fields plus a `tokio::time::Instant`; inject a `Clock` handle for testability, as
the upstream test does with a real `Clock`. The reducer is a `dyn LoadReducer` trait object
(see the `JvbLoadReducer` record). Metric update stays a gauge set after each tick. Error
handling: `create` panics upstream on a bad measurement-type config (fact 6, line 163); the
port returns a config error at startup instead.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Run the manager on tokio timers, one task total, no locks | Removes scheduler-thread and lock overhead; negligible either way | low | Checklist 3: this runs every 10 s, off the packet path; the win is simplicity, not throughput. Keep sampler work off the per-packet path (docs/10 S3) |

Checklist 5: at 10x scale nothing here breaks; the sampler's own cost is the concern of the
`PacketRateLoadSampler` record.

## Tests and fixtures

Port `JvbLoadManagerTest.kt` (threshold/debounce/hysteresis, `tests_to_port`) with paused
tokio time for `impactTime`. Port `LastNReducerTest.kt` with the `LastNReducer` record.
Fixtures: none; the tests inject values directly.

## Open questions

- Whether `averageParticipantStress` (fact 6) feeds anything besides the stats shim
  (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt:215).
  Grep found no other reader; resolve when porting the stats module.
