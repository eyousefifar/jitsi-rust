---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt
lang: kt
loc: 444
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: medium
requirements: [R-mx-004]
touchpoints: []
rust_crates: [tokio, tracing]
perf_items: 3
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTraceTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
---
## Purpose

`BandwidthAllocator` solves the per-receiver layer allocation. It orders the conference media sources by selection and speech activity, computes LastN-adjusted effective constraints, then greedily distributes the available bandwidth over `SingleSourceAllocation`s until a fixed point. It fires events when the allocation or the effective constraints change. It is pure decision logic; `PacketHandler` applies the result.

## In the system

One allocator lives inside each receiver's `BitrateController` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:91-100). `Endpoint` supplies the ordered endpoint list (`getOrderedEndpoints`, Endpoint.kt:292; supplier wired at Endpoint.kt:271) and forwards BWE updates from the transceiver (`bandwidthEstimationChanged` → `bandwidthChanged`, Endpoint.kt:1314-1319); the estimate itself comes from the configured engine, `GoogleCcEstimator` or `GoogCcNetworkController` (BitrateControllerConfig.kt:126-133). docs/02-media-plane.md#5 states the contract: the allocator consumes the estimate with a 15 percent change threshold (R-mx-004). docs/07-rust-port-architecture.md#3.3 lists it as pure logic to port with fixture tests.

## Behavior notes

1. State: `bweBps` (-1 = none), volatile `expired`, `effectiveConstraints` map, current `allocationSettings`, `lastUpdateTime`, and the last `allocation` (BandwidthAllocator.kt:66-112). Construction schedules the periodic re-allocation (BandwidthAllocator.kt:114-116).
2. `availableBandwidth` is `bweBps` when `trustBwe` is true, else `Long.MAX_VALUE` (BandwidthAllocator.kt:134-136).
3. `bandwidthChanged` ignores changes within the threshold and otherwise stores the estimate and runs `update` (BandwidthAllocator.kt:142-158).
4. Threshold rule: equal values never trigger; any transition involving -1 always triggers; otherwise the change must exceed `previousBwe * bweChangeThreshold` (default 15 percent, config `videobridge.cc.bwe-change-threshold`) (BandwidthAllocator.kt:420-442; BitrateControllerConfig.kt:33-42). This implements R-mx-004.
5. `update()` is `@Synchronized`. It flattens all endpoints' sources, sorts them with `prioritize` (on-stage first, then selection order, then speech-activity order), recomputes effective constraints, allocates, and compares (BandwidthAllocator.kt:172-226).
6. Selected sources for ordering = `onStageSources` followed by unseen `selectedSources` (BandwidthAllocator.kt:228-239).
7. The allocator fires `allocationChanged` only when `BandwidthAllocation.isTheSameAs` says the target layers changed, and `effectiveVideoConstraintsChanged` only when the effective constraints map changed (BandwidthAllocator.kt:195, 210-212, 221-225).
8. `allocate`: no sources → empty allocation. Budget = `assumedBandwidthBps` when set (>= 0), else `availableBandwidth` (BandwidthAllocator.kt:250-260).
9. Exactly one source may oversend: the first enabled on-stage source whose layer list has an oversend index (BandwidthAllocator.kt:262-268).
10. The distribution loop repeats while `remainingBandwidth` still changes. Per pass, in priority order: skip disabled-constraint sources; call `improve(remaining, allowOversend = i == oversendingIndex)`; subtract consumed bandwidth; mark `oversending` when remaining goes negative; stop the pass early while an on-stage source has not reached its preferred layer, so thumbnails stay off until on-stage is satisfied (BandwidthAllocator.kt:269-292).
11. Sources that ended with no layer but active layers are reported as suspended; the log summarizes at most 3 in detail (BandwidthAllocator.kt:294-312, 399-400).
12. Result aggregates per-source `targetBitrate`/`idealBitrate` into the final `BandwidthAllocation` (BandwidthAllocator.kt:313-321).
13. Per-source allocations are built with effective constraints, never raw receiver constraints, so sources outside LastN are never allocated bandwidth even if an earlier source overflows (BandwidthAllocator.kt:332-351).
14. Periodic re-allocation: `rescheduleUpdate` runs `update` on the CPU pool when the time since the last update exceeds `maxTimeBetweenCalculations`, then schedules the next check with +5 ms slack; `expire` cancels the task (BandwidthAllocator.kt:356-394).
15. `EffectiveConstraintsMap` is a map keyed by `MediaSourceDesc`, value `VideoConstraints` (BandwidthAllocator.kt:444).

## Rust design

`BandwidthAllocator<S: SourceProvider>` struct owned by the per-endpoint controller inside the endpoint task (docs/07 section 4 model). No `@Synchronized`: the endpoint task serializes `bandwidth_changed`, `update_settings`, `update`, and `endpoint_ordering_changed` through its inbound channel (R-mx-006). Fields: `bwe_bps: Option<u64>` (drop the -1 sentinel), `effective_constraints`, `settings: Arc<AllocationSettings>`, `allocation`, `last_update_time`. The event handler becomes a trait object the controller registers. The periodic tick comes from one tokio interval per allocator (or the endpoint's shared timer wheel, docs/10 S7) with the exact `max_time_between_calculations` semantics; the +5 ms slack can drop, it is scheduling noise.

Port facts 4, 8-10, 13 verbatim; they are the R-mx-04 observable behavior. Keep the fixed-point `while` loop shape but bound it: each `improve` either raises a target index or the loop stops, so termination is structural in Rust via an explicit pass counter assert.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): runs per BWE change, per constraints message, per speaker switch, and per period tick — never per packet. Upstream per update: rebuild of all source lists (line 180), fresh `SingleSourceAllocation`s (lines 333-351), `MediaSourceDesc`-keyed hash maps (fact 15). Upstream tracks this in `BitrateControllerPerfTest` at roughly 4.4-4.5 microseconds per speaker switch (BitrateControllerPerfTest.kt:31-52).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Key effective constraints by source name string (or interned id), not `MediaSourceDesc` object equality | Removes per-update hashing of descriptor objects; upstream notes the flow is "weird (and slow)" (BandwidthAllocator.kt:43-45) | low | Checklist item 3: object-keyed maps cost per lookup; ids are trivially hashable |
| Reuse a scratch `Vec` for sorted sources and per-source allocations across updates | Removes ~2 allocations per source per update on the speaker-switch path | low | Checklist item 1: the update rate scales with conference churn; buffers have a bounded shape |
| One shared timer wheel tick for all allocators instead of one scheduled task each | Fewer wakeups per conference at 100+ endpoints | medium | docs/10 S7: batch periodic decisions per tick; keep `max_time_between_calculations` budget semantics exact |

## Tests and fixtures

Port the four suites listed in `tests_to_port`. `BitrateControllerTest` (1722 loc) drives the allocator end to end through `BitrateController` with a fake clock and scheduler. `EffectiveConstraintsTest` pins LastN and effective-constraint outcomes. `BitrateControllerPerfTest` is the benchmark gate: keep its microsecond-per-speaker-switch metric as the Rust benchmark baseline (docs/10 section 6 M3). `BitrateControllerTraceTest` bounds allocation-change churn (< 20 changes in its scenario, BitrateControllerTraceTest.kt:55-78). No wire fixture needed; inputs are in-memory descriptors.

## Open questions

1. The exact default of `maxTimeBetweenCalculations` lives in the reference.conf defaults, not in this file; the Rust constant must match. resolved: shipped default is `max-time-between-calculations = 5 seconds` (jitsi-videobridge:jvb/src/main/resources/reference.conf:69, read via BitrateControllerConfig at BandwidthAllocator.kt:372).
2. Whether `allocations` must remain a set for wire-visible ordering of debug output. The Rust port uses `Vec`. resolved: Vec is fine — the only consumers are `size`, `any {}` in `isTheSameAs` (order-insensitive, BandwidthAllocation.kt:42-45) and debug rendering (`joinToString`/`forEach`, BandwidthAllocation.kt:53, 63); iteration order surfaces only in debug text, never wire behavior.
