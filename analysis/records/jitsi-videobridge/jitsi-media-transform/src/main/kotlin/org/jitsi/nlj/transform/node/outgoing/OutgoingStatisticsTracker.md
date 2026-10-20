---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt
lang: kt
loc: 164
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-010]
touchpoints: [RTP]
rust_crates: [tokio, serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
---

## Purpose

Observes every outgoing RTP packet and keeps per-SSRC send counters: packet count, octet count, and the most recent RTP timestamp. `RtcpSrUpdater` reads these to fill sender reports; stats and timeseries logging read the snapshots. Audio and video packet totals are tracked for aggregation.

## In the system

`RtpSenderImpl` constructs it and places it in the outgoing RTP pipeline after `MidStamper` and before `TccSeqNumTagger` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:142, 180-181). The RTCP pipeline's `RtcpSrUpdater` holds a reference and calls `getSsrcSnapshot(senderSsrc)` when it builds a sender report (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpSrUpdater.kt:27, 35; wiring RtpSenderImpl.kt:144, 217). Per-origin video bitrate stats feed the `sent_video_stream_stats` timeseries (OutgoingStatisticsTracker.kt:97-105).

## Behavior notes

1. Per-SSRC stats live in a `ConcurrentHashMap` keyed by SSRC; entries are created on first sight (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt:40, 69-71).
2. `observe` counts audio and video packets by packet subclass. Video bitrate trackers update only when the timeseries log is enabled, because those numbers are used only in the log (OutgoingStatisticsTracker.kt:49-67).
3. Per-origin video bitrate trackers are created lazily keyed by `PacketOrigin` (OutgoingStatisticsTracker.kt:47, 62-64).
4. Every packet updates its SSRC's `packetSent(length, timestamp)`, which bumps packet count, octet count, and the latest RTP timestamp under a per-SSRC lock (OutgoingStatisticsTracker.kt:69-72, 139-145).
5. `getNodeStats` emits per-SSRC JSON; `getNodeStatsToAggregate` emits only the audio and video totals, so aggregation does not sum per-SSRC maps across endpoints (OutgoingStatisticsTracker.kt:75-88).
6. `getSnapshot` returns per-SSRC snapshots and, when tracing is enabled, logs total and per-origin video bitrate in bps (OutgoingStatisticsTracker.kt:92-106).
7. `getSsrcSnapshot(ssrc)` returns null for an unknown SSRC (OutgoingStatisticsTracker.kt:108).
8. The tracker uses `BitrateCalculator.createBitrateTracker()`, the same windowed tracker as the receive path (OutgoingStatisticsTracker.kt:45; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:274).

## Rust design

A sync `ObserverNode` owned by the sender pipeline. `struct OutgoingStatisticsTracker { per_ssrc: HashMap<u32, SsrcStats>, num_audio: u64, num_video: u64, video_bitrate: Option<BitrateTracker>, video_bitrates_by_origin: HashMap<PacketOrigin, BitrateTracker> }`. Because the outgoing pipeline runs on the endpoint's ordered task (R-mx-006), the port drops both the `ConcurrentHashMap` and the per-SSRC `synchronized`: a plain `HashMap` with by-value counters is enough, exactly like the receive-side design in docs/07. Snapshots clone into a `Vec<(u32, SsrcSnapshot)>`; JSON rendering for stats endpoints uses `serde` types behind the stats API (R-mx-010), not on the packet path.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one map lookup and three integer writes per packet; allocations only when tracing is enabled or a new SSRC appears. No syscalls. At 10x scale the per-SSRC map grows with destination SSRC count, which is bounded by the endpoint's track set. S3 (single-writer ownership) is the applied technique.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace `ConcurrentHashMap` plus per-SSRC `synchronized` with single-owner `HashMap` and plain counters | Removes one lock acquire and one boxed-map probe per packet | low | Checklist item 3: the pipeline is already serialized per endpoint (R-mx-006); upstream's locks defend cross-thread reads (SR builder on another thread), which in Rust becomes a snapshot method taking `&self` under the same task |

## Tests and fixtures

No dedicated upstream test exists (unverified: none found in `src/test/.../outgoing/`). Acceptance: a unit test feeding audio and video packets across two SSRCs and asserting `getSsrcSnapshot` counts and the aggregate totals. Reason for empty `tests_to_port`: upstream has no test file for this class; its behavior is asserted indirectly through `RtcpSrUpdater` flows.

## Open questions

none
