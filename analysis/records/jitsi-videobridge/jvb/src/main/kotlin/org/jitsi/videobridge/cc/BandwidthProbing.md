---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt
lang: kt
loc: 158
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [RTP, transport-cc]
rust_crates: [tokio, tracing]
perf_items: 2
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BandwidthProbingConfig.kt]]"
---
## Purpose

The per-endpoint padding loop. Every `videobridge.cc.padding-period` tick (default 15 ms) it compares what the allocator wants (`currentIdealBps`) with what it sends (`currentTargetBps`) and with the latest bandwidth estimate, and sends that much probing traffic through the transceiver. It exists so the bandwidth estimator sees enough traffic to discover headroom above the current allocation (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt:34-50, 68-134). This is the bwe1 "classic" padding path that the `ProbingDataSender` record deferred to this package.

## In the system

`Endpoint` constructs it with two closures: `sendProbing` forwards to `transceiver.sendProbing`, and the supplier pulls `bitrateController.getStatusSnapshot()`; it sets `enabled = true` and registers the runnable with the endpoint's recurring-runnable executor (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:369-379). The executor is de-registered and probing disabled on expire (Endpoint.kt:1158-1159). BWE updates arrive from the transceiver's transport-cc engine through `TransceiverEventHandlerImpl.bandwidthEstimationChanged` (Endpoint.kt:1313-1320), the `TransportCcEngine.BandwidthListener` interface this class implements (BandwidthProbing.kt:37, 64-66). Debug state is embedded in the endpoint's stats (Endpoint.kt:1114).

The byte quota it computes is executed by [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]: RTX re-sends from the packet cache, then dummy padding on the local video SSRC. The snapshot fields come from `BitrateController` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:343-348). This loop is the probing half of R-mx-003/R-mx-004 (docs/02-media-plane.md#5): the allocator's ideal-vs-target gap drives the probe volume, so allocation semantics and probing cannot be ported independently.

## Behavior notes

1. The period is `config.paddingPeriodMs` (`videobridge.cc.padding-period`, default 15 ms; legacy `org.jitsi.videobridge.PADDING_PERIOD_MS`), inherited through `PeriodicRunnable` (BandwidthProbing.kt:37; jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BandwidthProbingConfig.kt:26-31; jvb/src/main/resources/reference.conf:65).
2. When disabled, each tick zeroes the three stats fields and returns; the byte leftover is untouched there (BandwidthProbing.kt:70-73, 42-49).
3. Needed padding is `currentIdealBps - currentTargetBps`. If it is below 1 bps or no endpoint has a non-ideal layer selected, the leftover is reset and the tick ends (BandwidthProbing.kt:81-87).
4. If the ideal bitrate already fits within the latest estimate (`currentIdealBps <= latestBwe`), nothing is sent; the stats are zeroed but the leftover is not reset (BandwidthProbing.kt:89-93).
5. Affordable padding is `latestBwe - currentTargetBps`; the sent amount is the minimum of needed and affordable (BandwidthProbing.kt:95-97).
6. `latestBwe` starts at -1 and changes only through `bandwidthEstimationChanged`; until an estimate exists, the affordable term is negative and nothing is sent (BandwidthProbing.kt:60-66, 89-97).
7. Byte math carries a fractional leftover across ticks: `bytesNeeded = paddingPeriodMs * paddingBps / 1000 / 8 + bytesLeftOver`, so sub-packet budgets accumulate instead of rounding away (BandwidthProbing.kt:52-58, 104-105).
8. Only when at least one full byte is needed does it call `sendProbing(activeSsrcs, bytesNeeded.toInt())`; the actual-sent shortfall carries into the next tick as leftover, floored at zero (BandwidthProbing.kt:122-129).
9. `probingBitrate` is a `BitrateTracker(5 s, 100 ms)` that tracks achieved padding rate for debug state only (BandwidthProbing.kt:50, 124, 136-143).
10. The time-series point `sent_padding` is built only when the trace logger is enabled (BandwidthProbing.kt:103-120, 131-133).
11. The `ProbingDataSender` interface is the single seam: SSRCs plus a byte count in, bytes actually sent out (BandwidthProbing.kt:149-157).

## Rust design

`struct BandwidthProbing { enabled: bool, latest_bwe: i64, last_needed_bps: i64, last_max_padding_bps: i64, last_padding_bps: i64, bytes_left_over: f64, probing_bitrate: BitrateTracker }` with `fn on_bandwidth_estimate(&mut self, bps: i64)` and `fn run_tick(&mut self, snapshot: &BitrateControllerStatusSnapshot, sender: &mut dyn ProbingDataSender)`.

The `PeriodicRunnable` plus recurring-runnable executor becomes one interval arm in the endpoint task's `tokio::select!` (or a shared timer-wheel tick, docs/10 S7): a 15 ms task per endpoint, times 100 endpoints, is exactly the wakeup multiplication the playbook says to avoid. A single 15 ms ticker that fans out to all endpoints keeps budget semantics identical while waking one task. The BWE listener callback becomes a plain method call on the same task, removing the cross-thread field writes.

`bytes_left_over` stays `f64`: the fractional accumulation is load-bearing (fact 7); do not switch to integer math. The snapshot supplier closure disappears — the endpoint task already owns the `BitrateController`, so `run_tick` reads the snapshot directly, removing one allocation per tick.

The byte quota continues to flow into the `ProbingDataSender` port per its record; the interface stays `send_probing(ssrcs: &[u32], num_bytes: usize) -> usize`. `Instant::now()` is never needed here: upstream uses receive times from `PacketInfo`, and this file uses none (`unverified` for `PeriodicRunnable` internals — blocker: the class lives in jicoco/jitsi-utils, neither cloned under `reference/`).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per tick: one `BitrateControllerStatusSnapshot` (a small data class) and, when tracing, one time-series point (BandwidthProbing.kt:78, 103-120). The direct-read design makes it zero.
2. Copies: none; scalar math.
3. Locks: none in this class. The `enabled` flag and stats are written by the probing executor thread and the BWE callback thread without synchronization upstream (BandwidthProbing.kt:40, 64-66) — benign races in practice, but the single-task port removes them by construction.
4. Syscalls: none; packet emission happens in the sender.
5. At 10x scale: 100 endpoints x ~67 ticks/s = 6700 wakeups/s on the probing executor, each doing arithmetic plus possibly a cache walk in `ProbingDataSender`. The wakeup count is the cost that breaks first; a shared ticker fixes it.
6. Techniques: S7 (one timer instead of per-endpoint timers), M4 (probe burst shape is estimator-visible; keep the byte-quota semantics exact).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| One shared 15 ms ticker for all endpoints instead of one recurring runnable each | Cuts timer wakeups from N x 67/s to 67/s bridge-wide | low | Checklist item 3/5: identical budget semantics, one wakeup instead of N (docs/10#2 S7) |
| Read the allocation snapshot by ownership instead of the `Supplier` closure | Removes one snapshot allocation per tick | low | Checklist item 1: the endpoint task already holds the controller; the closure exists only for thread bridging |

## Tests and fixtures

No upstream unit test exists for this class (`jvb/src/test` has no BandwidthProbing test — verified by grep of the test tree). Acceptance tests to write: (a) disabled tick sends nothing and zeroes stats; (b) needed-below-1-bps and no-non-ideal-layer early-outs reset leftover; (c) ideal-below-BWE early-out; (d) min(needed, affordable) sizing; (e) fractional leftover accumulation across ticks with partial `sendProbing` return (e.g. budget 1.5 packets/tick); (f) `latestBwe = -1` sends nothing. Fixture `rtp/`: none specific to this file; it shares the sender's cached-packet fixture set.

## Open questions

1. Fact 4 zeroes stats without resetting the leftover, unlike fact 3. Whether the difference is intentional; the port copies the current behavior either way. blocked: needs upstream git history of `run()` — the local jitsi-videobridge clone is too shallow to answer it (`git log -S` cannot reach the introduction commit).
2. The exact thread the recurring-runnable executor runs this on relative to the transceiver's BWE callback determines which unsynchronized fields can tear upstream (facts 3, 6); the single-task port makes the question moot. resolved: moot for the port — the Rust design runs probing and the BWE update on one task (docs/10#2 S3), so no unsynchronized fields remain; upstream, the executor is the shared `RecurringRunnableExecutor` on Endpoint.kt:1211 whose internals live in jitsi-utils (not cloned), so the exact upstream thread relationship stays open there.
