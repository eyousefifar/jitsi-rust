---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt
lang: kt
loc: 287
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-004, R-mx-007]
touchpoints: [RTP, transport-cc]
rust_crates: [tracing]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/VideoBitrateCalculatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/OutgoingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/VideoRtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeBudgetConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VideoQualityLayerLookup.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
---

## Purpose

Measures the incoming bitrate of a received stream so the allocator can fill the receiver's bandwidth without overshooting. The base class tracks one aggregate bitrate and packet rate per media type and answers "is this stream active". The video subclass additionally tracks bitrate per RTP layer and computes the measured cost of a keyframe per source.

## In the system

`RtpReceiverImpl` constructs one `VideoBitrateCalculator` and one audio `BitrateCalculator` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:145-146). The audio node runs after the silence discarder (RtpReceiverImpl.kt:240-242). The video node runs after the video parser and quality-layer lookup, before the VLA reader (RtpReceiverImpl.kt:254-257). Both are observer nodes: packets pass through untouched ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]] base). `active` backs `isReceivingAudio`/`isReceivingVideo` (RtpReceiverImpl.kt:150-151). `getKeyframeCost` flows through `RtpReceiver` into `Transceiver`, which installs it as the keyframe-cost supplier of `KeyframeRequester` (RtpReceiverImpl.kt:153; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:165; jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeRequester.kt:312). This implements the keyframe-budget discipline of docs/02-media-plane.md#4.4 item 6 and docs/10-performance-playbook.md M5.

## Behavior notes

1. Base `observe` feeds the packet length to a `BitrateTracker` and a count of 1 to a `RateTracker`, both timestamped with the injected clock (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/BitrateCalculator.kt:207-211).
2. `active` has a 10-second grace period from construction: any bitrate above zero counts. After that, the packet rate must reach the threshold. The grace path checks bitrate because the packet rate is only exposed rounded (BitrateCalculator.kt:195-205, 223-227).
3. Default activity threshold is 5 packets/s. The video subclass uses 1 packet/s because static screen sharing produces very low packet rates (BitrateCalculator.kt:181-185, 59-64).
4. Video `observe` first calls the base (aggregate rate), then updates the keyframe-cost tracker before the layer lookup. A packet with no known layer still counts toward the stream's keyframe statistics. A packet of an unparsed codec counts too, but no keyframe can be recognized on it (BitrateCalculator.kt:76-93).
5. The keyframe-cost map is empty unless keyframe budget limiting is enabled. The disabled path costs one emptiness check per packet (BitrateCalculator.kt:70-74, 85-86).
6. Layer lookup walks the volatile `mediaSourceDescs` array via `findRtpLayerDescs`. An empty result logs a warning and returns (BitrateCalculator.kt:95-100). The lookup matches packet encoding IDs to layer descriptors ([[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]] lines 141-145).
7. Each matched layer gets `updateBitrate(packet length, now)`. When a layer transitions from zero to nonzero rate, the node sets `packetInfo.layeringChanged = true` so downstream recalculates the bandwidth allocation (BitrateCalculator.kt:102-109). The zero-to-nonzero semantics live in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]] lines 168-176.
8. `getKeyframeCost(ssrc)` returns null when budget limiting is disabled, the source is unknown, or no encoding qualifies (BitrateCalculator.kt:120-124, 141-143).
9. `getKeyframeCost` sums, over the source's encodings, the mean keyframe size, the encoding bitrate, and the keyframe bitrate. An encoding is included only when its mean keyframe size is known, the tracker is warm, and its bitrate is positive (BitrateCalculator.kt:129-140). Per-encoding measurement comes from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]].
10. `SetMediaSourcesEvent` replaces the media-source array with a defensive copy, drops keyframe-cost trackers for SSRCs no longer signaled, and creates the missing ones when budget limiting is on (BitrateCalculator.kt:160-173).
11. Window and bucket sizes of the trackers come from config. Defaults depend on the BWE engine in use: `GoogleCc` defaults for the older estimator, `GoogleCc2` defaults otherwise (BitrateCalculator.kt:229-259). The window matches the bandwidth estimator so layer rates are comparable with the estimate.
12. `createSmoothedBitrateTracker` makes a longer-window tracker for bursty sources. Upstream's comment: a screen encoder may accumulate about a second of target bitrate while static, then spend it on one frame; libwebrtc tolerates up to 2.75 s between frames (BitrateCalculator.kt:269-283). Consumer: RtpLayerDesc.kt:95.
13. Node stats expose `bitrate_bps`, `packet_rate_pps`, `active`; the video subclass adds the budget flag, per-SSRC tracker states, and per-source keyframe costs (BitrateCalculator.kt:147-158, 215-219).

## Rust design

Two plain structs in the receive pipeline of the endpoint task. No async, no I/O.

- `struct BitrateCalculator { bitrate: BitrateTracker, packet_rate: RateTracker, active_threshold_pps: u32, start: Instant }`. Port `BitrateTracker`/`RateTracker` (fixed window, bucketed) from jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt as a shared util module.
- `struct VideoBitrateCalculator { base: BitrateCalculator, sources: ArcSwap<Vec<Arc<MediaSourceDesc>>>, keyframe_costs: HashMap<u32, KeyframeCostTracker> }`. The SSRC type is `u32` in the Rust port (Kotlin uses `Long`, wire SSRC is 32-bit).
- Ownership: the node lives inside the endpoint's receive pipeline task. That task is the only writer (events and packets both arrive on it), so the volatile field and the `ConcurrentHashMap` become plain owned fields. This is safe under the ordered per-endpoint processing of R-mx-006.
- Layer lookup returns a small `SmallVec<[Arc<RtpLayerDesc>; 2]>`; typical simulcast packets match one or two layers.
- Config: resolve `window_size`, `bucket_size`, and the smoothed variants once at startup from the selected BWE engine, not per query (fact 11). Keep the keyframe-budget disabled path a single boolean check, matching fact 5.
- Errors: an unknown-layer packet is a warning, not an error; keep it lazy under `tracing` so the string is not built per packet (upstream builds the template eagerly, BitrateCalculator.kt:98).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations on the base path are zero; the video path allocates the layer-desc collection per packet. Copies: none (reads length only). Locks: `MediaSourceDesc` lookups are `@Synchronized` per packet (MediaSourceDesc.kt:141-145). Syscalls: none. At 10x scale, per-layer trackers are bounded by the signaled layer count; nothing breaks first. Techniques: S3 applies (ownership); S1 partly (preallocated lookup vectors).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Own the keyframe-cost map and source snapshot per endpoint task (plain HashMap, ArcSwap read) | Removes one ConcurrentHashMap probe and one volatile read indirection per video packet | low | Ordered per-endpoint processing (R-mx-006) already serializes access; concurrent structures defend against nothing (docs/10#2 S3) |
| Make `MediaSourceDesc`/`RtpLayerDesc` immutable `Arc` snapshots so layer lookup needs no lock | Removes a lock acquire per video packet | low | Sources change only on re-signaling events; immutable snapshots make reads wait-free (docs/10#2 S3) |
| Lazy warning formatting for unknown-layer packets via `tracing` | Removes a string allocation per unmatched packet during signaling churn | low | Kotlin builds the template eagerly at BitrateCalculator.kt:98; unmatched packets are common right after re-signaling |

## Tests and fixtures

Port `VideoBitrateCalculatorTest.kt` (uses fake video packets and fake parsed packets, so no wire fixture is needed). It exercises layer-bitrate updates, `layeringChanged` on activation, keyframe-cost aggregation, and the event-driven tracker lifecycle. Also port the base-class activity logic through RtpReceiverImpl-level tests (grace period, thresholds).

## Open questions

- The exact warm-up semantics ("isWarm", mean keyframe size window) are defined in [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/KeyframeCostTracker.kt]]; this record only consumes them. Resolve any mismatch there, not here.
- Whether the audio calculator's 5 pps threshold is observable on the wire (it only gates `isReceivingAudio` in stats and timeouts). Resolve when porting endpoint timeout logic.
