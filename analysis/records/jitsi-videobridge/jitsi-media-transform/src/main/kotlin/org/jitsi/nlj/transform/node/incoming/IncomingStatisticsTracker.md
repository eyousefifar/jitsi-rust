---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt
lang: kt
loc: 356
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTP, RTCP, RTX]
rust_crates: [parking_lot]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingSsrcStatsTest.kt", "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PerSsrcMapCapTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/JitterStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
---

## Purpose

Collects the per-SSRC reception statistics an RTCP receiver report needs: extended highest sequence number, cumulative and fraction loss, interarrival jitter, and activity duration. It holds one `IncomingSsrcStats` per SSRC behind an observer node and exports consistent snapshots on demand.

## In the system

`RtpReceiverImpl` constructs it with the stream information store and places it on the RTP path after the pcap writer and before `PaddingTermination`, so it sees both audio and video but not RTCP (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:128, 233-234). The primary consumer is `RtcpRrGenerator.kt`: it runs `getSnapshotOfActiveSsrcs()` on a background executor and turns each snapshot into an RTCP report block (RtcpRrGenerator.kt:95-113). Snapshots also feed `TransceiverStats` (jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt:45). Docs/02-media-plane.md:122: the bridge generates its own RTCP per endpoint instead of forwarding it, and this node is the data source for the RR half.

## Behavior notes

Node level (IncomingStatisticsTracker.kt:41-107):

1. `observe` resolves the packet's payload type in the stream store. RTX payload types are skipped entirely: no jitter or loss tracking for RTX streams (IncomingStatisticsTracker.kt:51-58).
2. Per SSRC, stats are created on first sight with that packet's sequence number as base, keyed in an LRU-bounded synchronized map of at most 1024 SSRCs (IncomingStatisticsTracker.kt:44-49, 56-58, 103-106).
3. The RTP timestamp is translated to a wall-clock instant with the payload type's clock rate before it is handed over (IncomingStatisticsTracker.kt:59-62).
4. A packet without `receivedTime` updates nothing (IncomingStatisticsTracker.kt:63-65).
5. `getSnapshotOfActiveSsrcs` returns only SSRCs with packets since the previous call, and clears the activity flag. One flag per SSRC, so it must have exactly one caller; upstream uses it for RR generation (IncomingStatisticsTracker.kt:84-95).
6. `getSnapshot` returns all SSRCs without clearing flags (IncomingStatisticsTracker.kt:97-101).

`IncomingSsrcStats` (IncomingStatisticsTracker.kt:128-356), all under `statsLock`:

7. Expected packet count is the extended-sequence distance from base to max plus one: `(cycles shl 16) + seq` arithmetic (IncomingStatisticsTracker.kt:144-147, 198-208).
8. `durationActive` accumulates inter-arrival time only when the gap is below `ACTIVITY_TIMEOUT` of 1 s; a longer gap means the stream went inactive and returned, and does not count (IncomingStatisticsTracker.kt:154-158, 188-191, 257-262).
9. Probation starts at `INITIAL_MIN_SEQUENTIAL = 2` (RFC 3550 A.1: a source is valid after MIN_SEQUENTIAL packets in sequence). An in-sequence next packet decrements it; any gap or out-of-order packet resets it to 1 (IncomingStatisticsTracker.kt:167, 169-183, 265-274, 305-315). The probation counter is currently write-only: nothing reads it (unverified that it gates anything).
10. A newer packet with a gap of at most `MAX_DROPOUT = 3000` adds the gap to `cumulativePacketsLost`. A larger jump is a `TODO` and counts nothing (IncomingStatisticsTracker.kt:185, 271-278).
11. Sequence-number wrap (16-bit rollover between max and the new packet) increments `seqNumCycles` (IncomingStatisticsTracker.kt:279-282).
12. An older packet within `MAX_OOO_AMOUNT = 100` of the max decrements `cumulativePacketsLost`, because it was pre-counted as lost. Upstream notes duplicates can over-subtract. Older-than-100 is a `TODO` and counts nothing (IncomingStatisticsTracker.kt:171-176, 283-296).
13. Every older packet increments `outOfOrderPacketCount` and resets probation (IncomingStatisticsTracker.kt:294-295).
14. Jitter is updated per packet from sent and received instants by `JitterStats.kt`, which implements the RFC 3550 `J(i) = J(i-1) + (|D| - J(i-1))/16` recurrence (IncomingStatisticsTracker.kt:298-301; JitterStats.kt:36-80).
15. Snapshots are consistent copies under the lock; `Snapshot.computeFractionLost(previous)` returns Q8 fraction lost over the interval between snapshots, 0 when nothing was expected or nothing was lost (IncomingStatisticsTracker.kt:211-231, 332-342).
16. `reset(newBaseSeqNum)` exists only as a commented-out block; loss accounting never rebases after construction (IncomingStatisticsTracker.kt:233-243).
17. The class-level TODO states the lock exists only because snapshots are taken from another context, and suggests doing RR generation in the receive context instead (IncomingStatisticsTracker.kt:133-137).

## Rust design

Split into `IncomingStatisticsTracker` (node plus `HashMap<u32, IncomingSsrcStats>` under a 1024-SSRC LRU cap) and `IncomingSsrcStats` (plain struct with the counters of facts 7-14).

- The node runs on the endpoint's receive task. `RtcpRrGenerator` runs elsewhere, so per-SSRC state needs synchronization: use `parking_lot::Mutex` per stats struct, or better, a lock-free `crossbeam`-style snapshot. Preferred design: keep per-SSRC `Mutex<IncomingSsrcStats>` only while RR generation stays off-task (matches upstream shape, fact 17); the map itself lives behind an `RwLock` or is copied-on-write for snapshot walks.
- Snapshot type is a plain `Copy`-able struct (`num_received_packets: u64`, `num_received_bytes: u64`, `max_seq: u16`, `cycles: u16`, `expected: u32`, `cumulative_lost: i32`, `jitter: f64`, `duration_active: Duration`, `media_type: MediaType`). Note `cumulativePacketsLost` must be signed: fact 12 decrements.
- Keep `compute_fraction_lost(previous) -> u8` Q8 exactly; it lands directly in the RR report block wire field (RtcpRrGenerator.kt:102).
- Time: keep the injected clock discipline (`Instant` for receive times, `receivedTime` from PacketInfo). Jitter math ports from the JitterStats record.
- The `TODO` branches of facts 10 and 12 stay no-ops. They are upstream behavior; parity means counting nothing there.
- Probation can be ported as-is (write-only) or dropped; dropping it changes no observable output. Prefer porting as-is to keep the diff against upstream minimal, with a comment.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet: zero after the stats entry exists (lock, arithmetic, jitter update). Copies: none on the packet path; snapshots copy O(SSRCs) per RR interval, off the hot path. Locks: two per packet in the worst case (map + statsLock); the map lock can move off the hot path. Syscalls: none. At 10x scale: 1024 SSRCs of small structs, bounded; snapshot walks cost O(active SSRCs) per RR period. Techniques: S3, S7 (timer-driven RR generation already batches per tick).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace synchronized LRU map with per-endpoint-owned map plus per-SSRC mutex only for snapshot access | Removes one map lock per packet | low | Packet path and RR task are the only accessors; per-SSRC locks shrink the critical section to one stream (docs/10#2 S3) |
| Move RR generation onto the endpoint task (timer tick) so stats need no locks at all | Removes both locks per packet; snapshots become plain copies | medium | Upstream's own TODO proposes this (IncomingStatisticsTracker.kt:133-137); RR cadence is seconds, so batching on the S7 timer wheel is compatible |

## Tests and fixtures

Port `IncomingSsrcStatsTest.kt`: it drives sequence-number ordering, loss accounting, and the jitter recurrence against the published worked example (values from toncar.cz tutorial, test lines 55-70). Add a test that RTX payload types are not tracked and that wrap increments cycles (unverified whether upstream test covers wrap). No wire fixtures needed; packets are synthetic.

## Open questions

- `probation` is never read (fact 9). Confirm against git history whether it once gated RR emission; if not, it is dead state. Resolve by a grep of upstream history or by asking the RR port to assert it is unused.
- `convertRtpTimestampToInstant` semantics (fixed epoch base vs relative) live in jitsi-rtp's `RtpUtils`; the port must match it for jitter units. Resolve when porting `JitterStats`/`RtpUtils` (record for jitsi-rtp util unverified).
