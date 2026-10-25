---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/InterArrivalDelta.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/InterArrivalDelta.kt
lang: kt
loc: 181
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBweTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/InterArrival.java]]"
---
## Purpose

Groups packet-feedback records into send-time groups and computes the delta tuple (send-time delta, arrival-time delta, size delta) between consecutive groups. The deltas feed the trendline delay estimator. It is the WebRTC `inter_arrival_delta` shape (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/InterArrivalDelta.kt:28-35).

## In the system

`DelayBasedBwe` owns one instance and calls `computeDeltas` for every received feedback record; the result drives `TrendlineEstimator.update` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt:45, 106-129). The instance is created with `kSendTimeGroupLength = 5.ms` (DelayBasedBwe.kt:109, 238) and re-created whenever the stream is idle longer than `kStreamTimeOut`, which resets all grouping state (DelayBasedBwe.kt:108-110). The call passes `sendTime` from the feedback record, `receiveTime` as arrival, and the local processing time `atTime` as system time (DelayBasedBwe.kt:114-119). `DelayBasedBwe` itself is driven by `GoogCcNetworkController.onTransportPacketsFeedback` (GoogCcNetworkController.kt:407-412). This is the send-side counterpart of the classic receive-side `InterArrival` (linked record); that one groups by abs-send-time ticks on the receive path, this one groups by feedback send times (R-mx-003).

## Behavior notes

1. State: `currentTimestampGroup`, `prevTimestampGroup`, `numConsecutiveReorderedPackets` (InterArrivalDelta.kt:42-44). A `SendTimeGroup` holds accumulated size, first send time, latest send time, first arrival, completion time, last system time; all times default to the `NEVER` sentinel; a group is empty while `completeTime == NEVER` (InterArrivalDelta.kt:158-167).
2. First packet of an empty group only seeds send/first-send/first-arrival times; no delta is produced (InterArrivalDelta.kt:65-70).
3. A packet with `sendTime` older than the current group's first send time is reordered; it returns `computed = false` and changes no state (InterArrivalDelta.kt:71-73).
4. A packet starts a new group when it is not in a burst and its send time is more than `sendTimeGroupLength` past the group's first send time (InterArrivalDelta.kt:74, 125-133).
5. Deltas are produced only when the previous group also completed: send-time delta from group send times, arrival-time delta from completion times (InterArrivalDelta.kt:76-79).
6. Clock-offset guard: if `arrivalTimeDelta - systemTimeDelta >= kArrivalTimeOffsetThreshold` (3 s), log a warning, reset, and report nothing (InterArrivalDelta.kt:82-89, 176).
7. Negative arrival-time delta counts as a reorder. Three consecutive reorders (`kReorderedResetThreshold`) trigger a warning and a reset; a negative delta always returns `computed = false`; a non-negative delta clears the counter (InterArrivalDelta.kt:90-104, 174).
8. Size delta is the difference of accumulated group sizes, computed only on the delta path (InterArrivalDelta.kt:105).
9. On group completion the current group is promoted with `copy()` and the current group is re-seeded with the new packet (InterArrivalDelta.kt:108-113). Kotlin `data class copy` copies every field, including `lastSystemTime` — unlike the classic `InterArrival.java`, whose copy omits it (InterArrival.java:354-360 in the linked record).
10. A non-boundary packet only raises the group's send time to the max and then accumulates: `size += packetSize`, `completeTime = arrivalTime`, `lastSystemTime = systemTime` (InterArrivalDelta.kt:114-120).
11. Burst rule: same-send-time packets always belong to the burst; otherwise the packet is in a burst when the propagation delta is negative, the arrival delta is at most `kBurstDeltaThreshold` (5 ms), and the burst has lasted under `kMaxBurstDuration` (100 ms) (InterArrivalDelta.kt:135-150, 178-179).
12. `reset()` zeroes the reorder counter and installs two fresh groups (InterArrivalDelta.kt:152-156).

## Rust design

`struct InterArrivalDelta { group_length: Duration, current: SendTimeGroup, prev: SendTimeGroup, reorder_count: u32 }` with `SendTimeGroup` by value. No async, no I/O.

- Signature: `fn compute_deltas(&mut self, send_time: Ts, arrival_time: Ts, system_time: Ts, packet_size: i64) -> Deltas` where `Deltas { computed: bool, send_delta: Duration, arrival_delta: Duration, size_delta: i64 }` is `Copy` (InterArrivalDelta.kt:46-58). Timestamps use the `Ts(i64)` newtype from the NetworkTypes.kt record; "empty group" becomes `Option<Ts>` fields instead of the `NEVER` sentinel.
- Fact 9's full copy becomes `self.prev = self.current;` (a move) followed by re-seeding `self.current` in place; no allocation, and every field including `last_system_time` carries over.
- `reset()` overwrites both groups with `Default::default()`; no allocation (fact 12).
- Warnings of facts 6-7 become `tracing::warn!` events, including the upstream typo "restting" only if log-scraping tests demand it (otherwise fix the spelling).
- Unit choices: keep milliseconds as `i64` internally; the thresholds are 3 s, 5 ms, 100 ms constants (facts 6, 11).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per call: one result object in Kotlin; zero in Rust with a `Copy` return. `reset()` allocates two groups in Kotlin (fact 12); the port overwrites in place.
2. Copies: two group structs per call at most; scalar data, stays in registers/stack.
3. Locks: none.
4. Syscalls: none.
5. At 10x scale: O(1) arithmetic per feedback record. Nothing breaks first.
6. Technique: S1 discipline only (docs/10-performance-playbook.md#2).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| In-place group move/reset instead of new allocations on boundary and reset paths | Removes all heap traffic from the per-feedback-record path | low | Fixed-shape state re-used every call; heap churn buys nothing (docs/10#5 item 1) |

## Tests and fixtures

No dedicated `InterArrivalDeltaTest` exists (no test found under jitsi-media-transform/src/test — verified by grep of the test tree). `DelayBasedBweTest.kt` covers this class indirectly through `DelayBasedBwe` scenarios; port it and add golden unit tests for: group boundaries at 5 ms, burst chains (fact 11), reordered packets (facts 3, 7), the 3-reorder reset, and the clock-jump reset (fact 6). Pure logic; no wire fixture required.

## Open questions

1. Whether the group boundary and burst thresholds interact with the 5 ms group length in a way the trendline depends on beyond the raw deltas. The `DelayBasedBwe` and `TrendlineEstimator` records own that analysis; resolve there if a golden-test mismatch appears. resolved: nothing to answer statically — the interaction analysis is owned by analysis/records/jitsi-videobridge/jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.md and .../TrendlineEstimator.md (corpus complete); this record's deltas are the input, and the question only re-opens on a golden-test mismatch.
