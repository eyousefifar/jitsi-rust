---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/InterArrival.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/InterArrival.java
lang: java
loc: 374
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [abs-send-time]
rust_crates: [tracing]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseEstimator.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/OveruseDetector.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/InterArrivalDelta.kt]]"
---
## Purpose

Groups received packets by RTP-style timestamp and computes the delta tuple (timestamp delta, arrival-time delta, size delta) between two consecutive groups. The deltas feed the over-use estimator. Lineage: `webrtc/modules/remote_bitrate_estimator/inter_arrival.cc` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/InterArrival.java:24-35).

## In the system

`RemoteBitrateEstimatorAbsSendTime.Detector` constructs one per stream with `kTimestampGroupLengthTicks` (5 ms in expanded abs-send-time ticks), `kTimestampToMs`, and burst grouping enabled; it then calls `computeDeltas(timestamp, arrivalTimeMs, payloadSize, deltas, nowMs)` for every received packet (RemoteBitrateEstimatorAbsSendTime.java:71-92, 98, 258-266, 426-432). The timestamp argument is the 24-bit abs-send-time field shifted left by 8, so wraparound arithmetic works on 32 bits (RemoteBitrateEstimatorAbsSendTime.java:57-64, 207-210). The output deltas drive `OveruseEstimator.update` (linked record). The instance is created lazily and dropped after 2000 ms of silence, which resets all grouping state (RemoteBitrateEstimatorAbsSendTime.java:319-334). This runs inside the receive path per packet (docs/02-media-plane.md#5; R-mx-003).

## Behavior notes

Constants: burst delta threshold 5 ms, reordered-reset threshold 3 consecutive groups, arrival-time offset threshold 3000 ms (InterArrival.java:38, 71-72).

1. State: `currentTimestampGroup` and `prevTimestampGroup` plus a consecutive-reorder counter (InterArrival.java:55-67). A group holds first timestamp, latest timestamp, accumulated size, completion time, and last system time; a group is "empty" while `completeTimeMs == -1` (InterArrival.java:334-365).
2. `computeDeltas` (5-arg) rejects null or wrong-size output arrays (InterArrival.java:162-165). The 4-arg overload delegates with `systemTimeMs = -1` (InterArrival.java:147-153); the caller always uses the 5-arg form (RemoteBitrateEstimatorAbsSendTime.java:263-264).
3. First packet in an empty group only seeds `timestamp` and `firstTimestamp`; no delta is produced (InterArrival.java:169-175).
4. A packet older than half the 32-bit timestamp space is treated as reordered and returns false without state change. The test is `(timestamp - firstTimestamp) mod 2^32 < 0x80000000` (InterArrival.java:176-179, 304-332).
5. A packet starts a new group when it is not part of a burst and its unsigned distance from the group's first timestamp exceeds `kTimestampGroupLengthTicks` (InterArrival.java:180-181, 277-295).
6. Burst grouping (enabled here) keeps a packet in the current group when the propagation delta `arrivalTimeDelta - tsDeltaMs` is negative and `arrivalTimeDelta <= 5` ms. It throws if the current group is incomplete (InterArrival.java:99-126).
7. On group completion, with a completed previous group present, the method writes: timestamp delta as an unsigned 32-bit subtraction, arrival-time delta from completion times, and size delta from accumulated sizes (InterArrival.java:184-194, 232-234).
8. Clock-offset guard: when both groups have system times and `arrivalTimeDelta - systemTimeDelta >= 3000` ms, it logs a warning, calls `Reset()`, and returns false (InterArrival.java:196-211).
9. Negative arrival-time delta counts as a reorder. Three consecutive reorders trigger a warning and `Reset()`. Any non-negative delta clears the counter. A negative delta always returns false (InterArrival.java:213-231).
10. After emitting deltas, the current group becomes the previous group and the new packet starts a fresh current group (InterArrival.java:249-255).
11. Every packet accumulates `size += packetSize`, sets `completeTimeMs = arrivalTimeMs`, and sets `lastSystemTimeMs = systemTimeMs` (InterArrival.java:261-264).
12. `TimestampGroup.copy` copies only `completeTimeMs`, `firstTimestamp`, `size`, and `timestamp`. It omits `lastSystemTimeMs`, so a group keeps the system time of its own last packet from its tenure as current group (InterArrival.java:354-360). This subtlety matters for fact 8 and must be reproduced.
13. `Reset()` zeroes the reorder counter and allocates two fresh groups; it is the only steady-state allocation path, taken on the warning paths of facts 8-9 (InterArrival.java:368-373).
14. `TimestampUtils.subtractAsUnsignedInt32` and `latestTimestamp` come from the external `jitsi-utils` artifact, not this repo. Their exact wraparound semantics are `unverified` here — blocker: jitsi-utils source is not under `reference/`; fact 4 implies unsigned mod-2^32 subtraction.

## Rust design

`struct InterArrival` with two `TimestampGroup` values stored by value. No async, no I/O.

- Signature: `fn compute_deltas(&mut self, timestamp: u32, arrival_time_ms: i64, packet_size: usize, system_time_ms: i64) -> Option<Deltas>`, where `Deltas { timestamp_delta: u32, arrival_time_delta_ms: i64, size_delta: i64 }` is `Copy`. This replaces the mutable `long[3]` plus boolean (InterArrival.java:147-167) and removes fact 2's validation entirely by construction.
- Do the wraparound arithmetic with `u32::wrapping_sub`, which is exactly the mod-2^32 semantics of facts 4-5, 7. Keep `timestamp_to_ms_coeff` as `f64`. Keep group length in ticks as `u32`.
- Keep the group struct field-for-field, including the `last_system_time_ms` handling of fact 12. Represent "empty" as a distinct state or `Option` rather than the -1 sentinel (InterArrival.java:362-365).
- `Reset()` becomes `self.current = Group::default(); self.prev = Group::default(); self.reorder_count = 0;` with no allocation (fact 13).
- Warnings (facts 8-9) become `tracing::warn!` events. The `computed_deltas` and `reordered_packet` time-series points become trace events behind the trace level (InterArrival.java:236-245, 322-328).
- The `IllegalStateException` of fact 6 becomes unreachable by construction (the caller only asks about bursts for a non-empty group) or a typed error.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero in steady state; `Reset()` allocates only on the rare warning paths (fact 13).
2. Copies: none; scalar state.
3. Locks: none inside. The caller holds one monitor per packet (RemoteBitrateEstimatorAbsSendTime.java:200); the fix belongs to that record.
4. Syscalls: none.
5. At 10x scale: work per packet is O(1) arithmetic. Nothing breaks first.
6. Techniques: S1 discipline only (docs/10-performance-playbook.md#2); keep the zero-allocation property.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Return `Option<Deltas>` by value instead of a shared `long[3]` out-parameter | Removes the shared mutable buffer and its length checks from the per-packet path | low | A `Copy` struct moves in registers; aliasing a heap array per packet is pure overhead (docs/10#5 item 1) |

## Tests and fixtures

No upstream test covers this class (verified by grep of the test tree — no reference in jitsi-media-transform/src/test); `tests_to_port` is empty for that reason. The port must add golden tests: in-order packets across group boundaries, wraparound of the 32-bit timestamp space (fact 4), a burst chain (fact 6), a 3-reorder reset (fact 9), a clock-jump reset (fact 8), and the `lastSystemTimeMs` carry-over of fact 12. Pure logic; no wire fixture required.

## Open questions

1. The `jitsi-utils` `TimestampUtils` semantics are external to this repo (fact 14); until then treat `u32::wrapping_sub` as the assumed equivalent. blocked: jitsi-utils is not cloned under `reference/` — its `TimestampUtils` source cannot be read to confirm the mod-2^32 subtraction.
2. Whether any deployment disables burst grouping. This tree hard-codes it enabled (RemoteBitrateEstimatorAbsSendTime.java:260-261). resolved: it cannot be disabled — no config key exposes burst grouping anywhere in the jvb or jitsi-media-transform trees (grep for `enableBurstGrouping`/burst config finds only the hard-coded constructor argument), so every deployment runs it enabled.
