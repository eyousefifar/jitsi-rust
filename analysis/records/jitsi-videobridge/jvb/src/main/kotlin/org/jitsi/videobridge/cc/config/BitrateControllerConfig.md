---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt
lang: kt
loc: 142
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
---

## Purpose

Holds every congestion-control allocation setting of the `BitrateController` stack: BWE change threshold, receiver-constraint defaults, on-stage preferences, oversend policy, BWE trust, re-allocation period, assumed bandwidth limit, VLA target-bitrate use, and the initial ignore-BWE period (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt:30-142). One metaconfig property per setting; singleton via a companion `config` field (:30, 138-141).

## In the system

Consumers, all in the allocation package: `BitrateController` reads `trustBwe` (BitrateController.kt:117-119), `initialIgnoreBwePeriod` (:119), `useVlaTargetBitrate` (:218); `BandwidthAllocator` reads `initialMaxHeightPx` (:96), `bweChangeThreshold` (:436), `maxOversendBitrate` (:302), `maxTimeBetweenCalculations` (:372); `AllocationSettings` reads `initialMaxHeightPx` (:88), `assumedBandwidthLimit` (:148), `defaultMaxHeightPx` (:182); `SingleSourceAllocation` reads `maxOversendBitrate` (:150), `allowOversendOnStage` (:336), `useVlaTargetBitrate` (:375), `onstagePreferredHeightPx`/`onstagePreferredFramerate` (:464-471). Defaults live in `jvb/src/main/resources/reference.conf:45-95`.

## Behavior notes

1. `bweChangeThreshold` accepts, in order: legacy `org.jitsi.videobridge.BWE_CHANGE_THRESHOLD_PCT` and new `videobridge.cc.bwe-change-threshold-pct` (both divided by 100), then `videobridge.cc.bwe-change-threshold` used as-is; default 0.15 (BitrateControllerConfig.kt:37-44; reference.conf:47). This is the R-mx-004 "15 percent threshold".
2. `initialMaxHeightPx` and `defaultMaxHeightPx` both fall back to the deprecated `videobridge.cc.thumbnail-max-height-px` key with a soft-deprecation warning; defaults 0 and 180 (BitrateControllerConfig.kt:46-57; reference.conf:49, 54 — the comment at :50-53 warns a non-zero initial value races client readiness).
3. `onstagePreferredHeightPx` (legacy `ONSTAGE_PREFERRED_HEIGHT`) and `onstagePreferredFramerate` (legacy `ONSTAGE_PREFERRED_FRAME_RATE`) default to 360 px and 30 fps (BitrateControllerConfig.kt:63-74; reference.conf:55-56). This resolves the open question in the SingleSourceAllocation record (its fact 15). `allowOversendOnStage` derives from the inverted legacy suspend booleans, then the direct key; default true (BitrateControllerConfig.kt:80-84; reference.conf:57-59). `maxOversendBitrate` parses a `Bandwidth` string; default 500 kbps (BitrateControllerConfig.kt:89-92; reference.conf:61).
5. `trustBwe` (legacy `TRUST_BWE`) defaults true; when false the controller treats the estimate as unlimited (BitrateControllerConfig.kt:95-102; reference.conf:62; BitrateController.kt:118). `maxTimeBetweenCalculations` is new-config only; default 5 seconds (BitrateControllerConfig.kt:108-110; reference.conf:69) — this resolves the open question in the BandwidthAllocator record.
6. `assumedBandwidthLimit` is optional (`optionalconfig`, nullable `Bandwidth`); unset by default — reference.conf:82 shows it commented out (BitrateControllerConfig.kt:112-115). `useVlaTargetBitrate` defaults false; when false the allocator uses measured bitrate, not the VLA target (BitrateControllerConfig.kt:117-119; reference.conf:86; SingleSourceAllocation.kt:375).
7. `initialIgnoreBwePeriod` resolves the optional explicit `videobridge.cc.initial-ignore-bwe-period`, else an engine-dependent default: 10 seconds for GoogleCc, 0 seconds for GoogleCc2 (BitrateControllerConfig.kt:121-136; jitsi-media-transform/src/main/resources/reference.conf:16, 21). The default engine is GoogleCc2 (jitsi-media-transform/src/main/resources/reference.conf:6), so the effective default is 0 seconds. The engine setting comes from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]].

## Rust design

A plain `CcConfig` struct built once at startup: `bwe_change_threshold: f64`, `initial_max_height_px: u32`, `default_max_height_px: u32`, `onstage_preferred_height_px: u32`, `onstage_preferred_framerate: f64`, `allow_oversend_onstage: bool`, `max_oversend_bitrate: Bandwidth`, `trust_bwe: bool`, `max_time_between_calculations: Duration`, `assumed_bandwidth_limit: Option<Bandwidth>`, `use_vla_target_bitrate: bool`, `initial_ignore_bwe_period: Duration`. Key-mapping rules to keep: legacy-first order (facts 1, 3, 5), the percent division (fact 1), the inverted suspend booleans (fact 3), the shared deprecated thumbnail key (fact 2), and the engine-dependent fallback (fact 7), resolved eagerly at load time so the runtime `when` disappears. Legacy `org.jitsi.videobridge.*` keys stay in the loader only.

## Performance opportunities

None applies. The file runs once at startup. Checklist (docs/10-performance-playbook.md#5) item 6: every consumer sits on the allocation path, not the packet path; their costs are covered by the BitrateController and BandwidthAllocator records.

## Tests and fixtures

No upstream test targets this file (grep over `jvb/src/test` finds none). Written reason for the empty `tests_to_port` (docs/11 section 3.1 rule 2): acceptance is the ported allocation behavior at the verified defaults — threshold 0.15, initial 0 px, default 180 px, on-stage 360x30, oversend 500 kbps allowed, re-calculation 5 s, ignore-BWE 0 s under GoogleCc2.

## Open questions
none
