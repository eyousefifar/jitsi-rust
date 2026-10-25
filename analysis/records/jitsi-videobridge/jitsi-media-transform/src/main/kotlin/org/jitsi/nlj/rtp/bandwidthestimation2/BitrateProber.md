---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt
lang: kt
loc: 274
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [transport-cc, RTP]
rust_crates: [tracing]
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProberTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/ProbeController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
---
## Purpose

Queues probe clusters (rate, byte count, packet count) and schedules when probe packets should leave, so the estimator can measure the path at rates above the current estimate. It never sends packets itself; it tells the engine when and how much to send, and consumes send confirmations. Port of WebRTC `bitrate_prober.{h,cc}` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BitrateProber.kt:36-39).

## In the system

`GoogCcTransportCcEngine` owns the only instance (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:73). Cluster requests originate in `ProbeController` inside `GoogCcNetworkController` and reach the prober through the engine's `processUpdate` (GoogCcTransportCcEngine.kt:286-293). The engine feeds `onIncomingPacket` for un-paced media packets (GoogCcTransportCcEngine.kt:186-199), runs the probe timer via `maybeScheduleProbing` (GoogCcTransportCcEngine.kt:311-340), calls `currentCluster`/`recommendedMinProbeSize`, invokes the `sendProbing` callback, and reports `probeSent` (GoogCcTransportCcEngine.kt:323-338). `stop()` disables probing (GoogCcTransportCcEngine.kt:264-269). Probe results come back through transport-cc feedback via `ProbeBitrateEstimator` in the controller (GoogCcNetworkController.kt:380-388). This realizes the probing half of R-mx-003 (docs/02-media-plane.md#5; probing sends cached packets, padding, or garbage per docs/02-media-plane.md#4).

## Behavior notes

1. Config: max probe delay 20 ms, min packet size 200 bytes, allow-start-immediately false; the engine mutates the last one through `setAllowProbeWithoutMediaPacket` (BitrateProber.kt:44-48, 68-71). No main-tree caller of `setAllowProbeWithoutMediaPacket` exists (grep of main sources).
2. Cluster lifetime: at most 5 pending clusters; clusters older than 5 seconds relative to a new request's timestamp are dropped first (BitrateProber.kt:41-42, 90-96).
3. `createProbeCluster` requires the prober to be enabled and `minProbeDelta > 0`, and asserts the computed min-bytes is non-negative; the cluster carries `PacedPacketInfo(minProbes = targetProbeCount, minBytes = rate * duration, id)` (BitrateProber.kt:86-120).
4. States: kDisabled, kInactive, kActive (BitrateProber.kt:197-208). `setEnabled(false)` moves Active or Inactive to Disabled and back only from Disabled (BitrateProber.kt:56-66).
5. Activation gate: a cluster plus either allow-start-immediately, or an incoming packet at least `min(recommendedMinProbeSize(), minPacketSize)` bytes (BitrateProber.kt:234-261).
6. `nextProbeTime` returns `Instant.MAX` when not active or no clusters remain (BitrateProber.kt:126-132); `maybeSetActiveState` arms `nextProbeTime = Instant.MIN` before turning Active (BitrateProber.kt:234-239).
7. `currentCluster` drops the head cluster when the next-probe time is finite and more than 20 ms in the past (warn log), going Inactive when the queue empties; otherwise it returns a copy of the head `PacedPacketInfo` with `probeClusterBytesSent` filled (BitrateProber.kt:135-157).
8. `recommendedMinProbeSize` is `sendBitrate * minProbeDelta` of the head cluster (BitrateProber.kt:162-168).
9. `probeSent` stamps `startedAt` on the first probe, accumulates sent bytes and probe count, sets `nextProbeTime = startedAt + sentBytes / sendBitrate`, removes the cluster once both the byte and probe minima are met, and goes Inactive when the queue empties (BitrateProber.kt:173-195, 221-232).
10. `isProbing` is true only in kActive (BitrateProber.kt:76).
11. The engine skips `onIncomingPacket` for packets that already carry probe info, so probe packets do not re-trigger activation (GoogCcTransportCcEngine.kt:189-198).

## Rust design

`struct BitrateProber { state: ProbingState, clusters: VecDeque<ProbeCluster>, next_probe_time: Option<Instant>, config: BitrateProberConfig }` with `Option<Instant>` replacing the `Instant.MIN/MAX` sentinels (`None` = not scheduled, plus a distinct armed state for `Instant.MIN`, or an enum `NextProbe { NotScheduled, Asap, At(Instant) }` which is clearest). `ProbeCluster { pace_info: PacedPacketInfo, sent_probes: u32, sent_bytes: i64, min_probe_delta: Duration, requested_at: Instant, started_at: Option<Instant> }`. Keep the `check` assertions as `debug_assert!` with the same conditions (facts 3, 9). Tracing replaces the logger. The `sendProbing` callback stays in the engine; the prober stays pure state, which keeps it unit-testable with a fake clock exactly as `BitrateProberTest` does.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): the prober runs per sent packet (one gate check, fact 11) and per probe send; probe packets are extra traffic on the UDP path. Allocations: one `PacedPacketInfo` copy per `currentCluster` call (BitrateProber.kt:154) and deque churn per cluster; both are per-probe, not per-packet. Locks: none inside; the engine serializes with a monitor (GoogCcTransportCcEngine.kt:185, 223). Syscalls: none here; the engine's one-shot timer per probe burst is the cost driver (GoogCcTransportCcEngine.kt:323-338). At 10x scale, pending clusters are capped at 5 (fact 2), so nothing grows. No section 2-4 technique applies to this class; the batching choice belongs to the engine record.

None applies: bounded queue, integer time arithmetic, no per-media-packet allocation (BitrateProber.kt:41-42, 258, 268).

## Tests and fixtures

Port `BitrateProberTest.kt` wholesale (509 lines, 15 cases): state and inter-probe timing (lines 43-120), no probing without recent packets (121-146), delayed-probe discard (147-185), pending-cluster limit (186-230), small-packet gate (231-273), probe size at high rate and from config (274-319), minimum probe packets and byte scaling (320-406), cluster timeout (407-464), and immediate probing when configured (465-508). Pure logic with a fake clock; no wire fixture needed.

## Open questions

1. `setAllowProbeWithoutMediaPacket` has no main-tree caller; upstream WebRTC calls it from `pacing_controller` setup. Confirm nothing in the Rust engine needs it before dropping it. resolved: drop it — str0m's pacer has no equivalent knob (its API is `start_probe(ProbeClusterConfig)`/`active_cluster`/`check_probe_complete` plus `PacerReason`, reference/str0m/src/pacer/mod.rs:26-50, 144-163), and probe-without-media behavior is governed by str0m's own pacing policy; nothing in the Rust engine wiring would call it.
2. Probe packets are sent by the engine callback `sendProbing` (GoogCcTransportCcEngine.kt:55, 333-334). Which packet types the bridge actually sends as probes (cached, padding, garbage) is decided outside this file. resolved: see analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.md and .../GoogCcTransportCcEngine.md (corpus complete) — RTX re-sends from the packet cache first, then dummy padding/garbage packets on the local video SSRC (ProbingDataSender.kt:150-189).
