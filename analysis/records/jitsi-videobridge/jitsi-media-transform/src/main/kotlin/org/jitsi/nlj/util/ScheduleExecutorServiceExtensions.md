---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ScheduleExecutorServiceExtensions.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ScheduleExecutorServiceExtensions.kt
lang: kt
loc: 25
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
---

## Purpose

One Kotlin extension on `ScheduledExecutorService`: `schedule(command: KFunction0<Unit>, delay: Duration)` delegates to the Java `schedule(Runnable, millis, MILLISECONDS)` overload (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ScheduleExecutorServiceExtensions.kt:24-25). It exists only so call sites can pass a method reference plus a `java.time.Duration`.

## In the system

The only consumer is `RtcpRrGenerator.doWork`, which reschedules itself with `backgroundExecutor.schedule(this::doWork, reportingInterval)` where `reportingInterval = 500.ms` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt:139, 147). The other scheduled call sites in the tree use the three-argument Java overload directly and do not go through this extension: `RetransmissionRequester` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt:177-181) and `GoogCcTransportCcEngine` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:323, 338). Verified by grep of the whole clone.

## Behavior notes

1. The extension converts the `Duration` to milliseconds and delegates to `schedule(command, millis, TimeUnit.MILLISECONDS)`; `KFunction0` is runnable, so it passes through unchanged (ScheduleExecutorServiceExtensions.kt:24-25).
2. Sub-millisecond delays truncate to zero milliseconds (ScheduleExecutorServiceExtensions.kt:25).

## Rust design

Reason for `drop`: this file is JVM type-system glue between Kotlin function references and the Java executor API. Rust has no such gap. Each call site uses `tokio::time` directly: `RtcpRrGenerator` becomes a `tokio::time::interval(Duration::from_millis(500))` loop (500 ms from RtcpRrGenerator.kt:147), which also removes the self-rescheduling pattern and its drift. Nothing observable on the wire changes; the schedule period is the only behavior to preserve.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the file is a delegation wrapper; it has no allocations, copies, locks, or syscalls of its own. (5) nothing changes at scale. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | glue code; the timing behavior moves into `tokio` at the call sites (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: no upstream test targets this file, and it is dropped. The ported `RtcpRrGenerator` tests assert the 500 ms period instead.

## Open questions

- none
