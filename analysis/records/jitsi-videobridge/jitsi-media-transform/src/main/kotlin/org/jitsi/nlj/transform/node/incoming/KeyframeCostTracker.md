---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt
lang: kt
loc: 250
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTrackerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ParsedVideoPacket.kt]]"
---

## Purpose

Measures, for one RTP stream (one SSRC), what a keyframe costs relative to that stream: the mean keyframe size, the rate of keyframe bytes, and the total stream bitrate. It is codec-agnostic: a frame is all packets sharing an RTP timestamp, and it is a keyframe when any of those packets is marked as one (KeyframeCostTracker.kt:32-48). This feeds the keyframe-request budget of docs/02-media-plane.md#4.4 item 6 (docs/10 M5: PLI storms are a self-inflicted outage).

## In the system

The only consumer is `VideoBitrateCalculator`. It creates one tracker per primary SSRC when `KeyframeBudgetConfig.enabled` (BitrateCalculator.kt:168-169), feeds it every video packet before the layer lookup (BitrateCalculator.kt:86-93), and aggregates `getMeanKeyframeSize`, `getStreamBitrate`, `getKeyframeBitrate`, and `isWarm` into a `KeyframeCost` (BitrateCalculator.kt:120-145). That cost reaches `KeyframeRequester` as the keyframe-cost supplier wired by `Transceiver` (Transceiver.kt:165; KeyframeRequester.kt:312). The keyframe flag itself comes from `ParsedVideoPacket.isKeyframe`, set by the codec parsers; an unparsed video packet passes `false`, which only means "keyframe not recognized on this packet" (BitrateCalculator.kt:83-91).

## Behavior notes

1. Frame model: packets with the same RTP timestamp form one frame; `isKeyframe` is sticky across the frame's packets; frame size is the byte sum. VP8 and AV1 mark only the first keyframe packet, VP9 only spatial layer 0, while upper K-SVC spatial layers share the key picture's timestamp, so the model reads the whole keyframe for each codec (KeyframeCostTracker.kt:38-41, 98-124).
2. Simulcast encodings do not share a timestamp base, hence one tracker per SSRC (KeyframeCostTracker.kt:48).
3. All public methods are `@Synchronized`; `numKeyframes` and `lastKeyframeSize` are additionally `@Volatile` for lock-free reads (KeyframeCostTracker.kt:50-84, 90, 168-204).
4. Activity: `activeSinceMs` is set on the first packet, and reset to now whenever the stream tracker's accumulated bytes over the window hit zero, that is, after one full window of idle. A resumed stream is treated as newly started (KeyframeCostTracker.kt:64-69, 92-95).
5. Frame lookup is a linear scan of in-flight frames by timestamp. Frames stay in first-arrival order (KeyframeCostTracker.kt:57-58, 98).
6. A new frame whose timestamp is older than the newest triggers one of two guards: a backwards jump of at least `LARGE_JUMP_TICKS = 90_000` (1 s at 90 kHz) is a restarted timeline, which folds and clears all frames and state; a timestamp at or before `lastFoldedTimestamp` is a late packet of an already-folded frame and is dropped (KeyframeCostTracker.kt:100-113, 244-248).
7. `foldExpired` folds every frame idle for at least `GRACE_PERIOD = 250 ms`, and, once more than `MAX_FRAMES = 32` frames are in flight, folds the excess. The grace period lets reordered or retransmitted packets join their frame and lets a paced-out keyframe be measured whole; a frame with no successor (static source) is folded the same way (KeyframeCostTracker.kt:43-46, 126-139, 233-238).
8. Folding a keyframe with bytes: the EWMA `meanKeyframeBits = mean*(1-alpha) + bits*alpha` with `alpha = 0.25` (first keyframe seeds the mean), sets `lastKeyframeSize`, increments `numKeyframes`, and adds the frame bytes to the keyframe bitrate tracker (KeyframeCostTracker.kt:141-148, 221).
9. `lastFoldedTimestamp` advances to the newest folded frame timestamp; packets at or before it are ignored (fact 6; KeyframeCostTracker.kt:61-62, 149-153).
10. Measurement window: `(now - activeSince)` clamped to `[WARM_UP = 1 s, BITRATE_WINDOW = 10 s]`. The warm-up floor stops the first packets of a stream, typically a keyframe, from being read as an unsustainable rate (KeyframeCostTracker.kt:156-162, 224-242).
11. `getMeanKeyframeSize` folds expired frames first (a keyframe with no successor still counts), then returns the rounded EWMA or null when no keyframe was observed (KeyframeCostTracker.kt:164-172).
12. `isWarm` is true once the stream has been active for at least 1 s (KeyframeCostTracker.kt:174-179). `getStreamBitrate` and `getKeyframeBitrate` divide the accumulated bytes of their trackers by the measurement window; both trackers use a 10 s window with 500 ms buckets (KeyframeCostTracker.kt:73-74, 181-200, 229-231).
13. `debugState` folds, then emits mean/last keyframe bits, counts, both bitrates, activity, warm flag, in-flight frame count, and the newest frame's bytes and keyframe flag (KeyframeCostTracker.kt:202-218).
14. Timestamp comparisons use `RtpUtils` 32-bit wraparound-safe comparisons and differences (KeyframeCostTracker.kt:100-108, 116, 150; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt).

## Rust design

`struct KeyframeCostTracker` as a plain owned struct. No async, no I/O.

- State: `frames: VecDeque<Frame>` (in-flight, first-arrival order, `Frame { timestamp: u32, last_seen_ms: i64, bytes: u64, is_keyframe: bool }`), `newest_timestamp: Option<u32>`, `last_folded_timestamp: Option<u32>`, `active_since_ms: Option<i64>`, `mean_keyframe_bits: f64`, two `BitrateTracker`s, `num_keyframes: u32`, `last_keyframe_size: u64`. `Option` replaces the `NO_TIMESTAMP = -1` and `activeSinceMs < 0` sentinels.
- `NO_TIMESTAMP` sentinel removal is safe: every branch maps to `Option::is_some`/`None` with identical outcomes.
- Concurrency: the tracker lives in the endpoint's receive task behind the video bitrate calculator. Only `debugState`-style stats reads come from elsewhere; expose `num_keyframes` and `last_keyframe_size` through an `AtomicU32`/`AtomicU64` to mirror the upstream `@Volatile` reads, and serialize the rest by task ownership (R-mx-006).
- Port the RtpUtils 32-bit timestamp comparisons from the jitsi-rtp record; do not re-derive.
- Keep the constants (`ALPHA`, `BITRATE_WINDOW`, `BITRATE_BUCKET`, `GRACE_PERIOD`, `MAX_FRAMES`, `WARM_UP`, `LARGE_JUMP_TICKS`) as named module constants with the upstream comments; they are behavior, not tuning.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet: zero when the frame is found; one `Frame` per new frame timestamp; the linear scan is O(in-flight frames) with a 32-frame cap. Copies: none (reads length and timestamp). Locks: one `@Synchronized` per observed packet plus one per stats read; task ownership removes it. Syscalls: none. At 10x scale: bounded state (32 frames x ~40 bytes per SSRC, 1024 SSRCs per receiver); nothing breaks first. Technique: S3.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Per-SSRC linear scan kept, but frames stored in a small `VecDeque` with by-value frames and no per-observe boxing | Zero heap churn after frame start; scan stays cache-resident (max 32 entries) | low | Frames are fixed-shape and few; a map would cost more than the scan (docs/10#2 S1) |

## Tests and fixtures

Port `KeyframeCostTrackerTest.kt` wholesale. It covers: first-packet-only keyframe marking (VP8/AV1), spatial-layer-0 marking with upper layers counted (VP9 K-SVC), static-source folding, keyframes paced past the grace period, delta frames not counted, late packets joining their frame, late keyframe marking via retransmission, out-of-first-arrival-order frames, post-fold packets ignored, timeline restart on a large backwards jump, the alpha weighting, and the keyframe bitrate. Pure logic with synthetic packets: no fixtures needed.

## Open questions

- `foldExpired` folds an extra frame only when `frames.size > MAX_FRAMES` is already true while iterating, so it can fold down to near-empty in one pass; the exact eviction set ordering under overload is only exercised indirectly by tests. Resolve by a targeted unit test during the port.
- Whether `getTimestampDiff` is signed wraparound-safe for values just below `LARGE_JUMP_TICKS` in both directions; port the RtpUtils record's semantics before this one's guard logic.
