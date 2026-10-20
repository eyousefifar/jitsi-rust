---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudget.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudget.kt
lang: kt
loc: 77
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudgetTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---

## Purpose

A byte budget over a fixed 500 ms window. It tracks how many bytes a sender may still send against a target rate, and whether it is over or under budget. It is the WebRTC `interval_budget` shape (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/IntervalBudget.kt:24-27).

## In the system

`AlrDetector` holds the only instance, `IntervalBudget(0, canBuildUpUnderuse = true)`, and uses it to detect application-limited regions (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AlrDetector.kt:90). Per sent packet it calls `useBudget(bytes)` and `increaseBudget(deltaTimeMs)` (AlrDetector.kt:47-58); when the GoogCC estimate changes, `setEstimatedBitrate` scales the target by the usage ratio and calls `setTargetRateKbps` (AlrDetector.kt:77-80). The ALR signal then feeds probe decisions in `GoogCcNetworkController` (GoogCcNetworkController.kt:127-128, 369-376). So this code runs once per sent packet on the send hot path.

## Behavior notes

1. State: `targetRateKbps`, `maxBytesInBudget`, `bytesRemaining`. The constructor applies the initial target (IntervalBudget.kt:33-39).
2. `setTargetRateKbps` sets `maxBytesInBudget = kWindowMs * rate / 8` and clamps `bytesRemaining` into `[-maxBytesInBudget, maxBytesInBudget]` (IntervalBudget.kt:41-45).
3. `increaseBudget(deltaTimeMs)` adds `rate * delta / 8` bytes. If the budget was negative, or `canBuildUpUnderuse` is set, credit accumulates up to the max; otherwise last interval's underuse is discarded and only the new bytes count (IntervalBudget.kt:48-57).
4. `useBudget(bytes)` subtracts and clamps at `-maxBytesInBudget` (IntervalBudget.kt:59-61).
5. `bytesRemaining()` reports `max(0, bytesRemaining)`, so an overuse reads as zero credit (IntervalBudget.kt:63).
6. `budgetRatio()` returns 0.0 when the max is zero, else the signed ratio including negative values; AlrDetector compares it against positive start and negative stop thresholds (IntervalBudget.kt:65-70; AlrDetector.kt:60-67).
7. The window is the constant `kWindowMs = 500` (IntervalBudget.kt:74-76).

## Rust design

`struct IntervalBudget { target_rate_kbps: i64, max_bytes: i64, bytes_remaining: i64, can_build_up_underuse: bool }` with the same four methods. No async, no errors, no allocation.

- Keep integer truncation semantics exactly: all arithmetic is integer division that truncates toward zero (facts 2-4). Use `i64` throughout; the Kotlin `Int * Long` expression already widens to `Long` (IntervalBudget.kt:49).
- The signed `bytes_remaining` field and the clamping order of fact 2 must match; the ALR state machine's hysteresis depends on the ratio sign (fact 6).
- Rates stay in kbps to keep the truncation identical; do not convert to bps internally.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero; pure integer arithmetic (facts 2-6).
2. Copies: none.
3. Locks: none; the owning AlrDetector is itself single-threaded by contract.
4. Syscalls: none.
5. At 10x scale: constant work per packet. Nothing breaks first.
6. Technique: none applies beyond keeping the zero-allocation property (docs/10-performance-playbook.md#2, S1 discipline).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Already allocation-free integer math; any change risks truncation drift (docs/10#5 item 6) |

## Tests and fixtures

Port `IntervalBudgetTest.kt` wholesale. It is the WebRTC `interval_budget_unittest` port and covers initial state, underuse with and without `canBuildUpUnderuse`, overuse compensation, and the rate-change clamp (IntervalBudgetTest.kt:34-40 onward). Pure logic; no fixture needed.

## Open questions

none
