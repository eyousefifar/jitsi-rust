---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt
lang: kt
loc: 64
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
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControlTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayBasedBwe.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/DelayIncreaseDetectorInterface.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TrendlineEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlInput.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java]]"
---

## Purpose

Shared constants and small types for the GoogCC2 bandwidth-estimation stack: the floor bitrate `kCongestionControllerMinBitrate`, the `kBitrateWindow` constant, the `RateControlInput` sample type, and the `BandwidthUsage` three-state signal. It is a Kotlin restatement of WebRTC `bwe_defines.h` plus `bandwidth_usage.h` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt:26-64).

Disambiguation: same-named types exist in the classic receive-side estimator, `RateControlInput.java` and `BandwidthUsage.java` under `remotebitrateestimator/`. Those serve the REMB-era engine. These serve GoogCC2 only. Do not merge the two ported modules.

## In the system

`AimdRateControl` consumes `RateControlInput`, floors its bitrate at `kCongestionControllerMinBitrate`, and checks `kBitrateWindow <= 5 s` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AimdRateControl.kt:56, 141-142, 202, 210). `GoogCcNetworkController` clamps its min data rate with the same constant (GoogCcNetworkController.kt:242, 711). `BandwidthUsage` flows from `TrendlineEstimator.state()` through `DelayBasedBwe` into `RateControlInput.bwState` (TrendlineEstimator.kt:150; DelayBasedBwe.kt:54, 202). The types live in `bridge::bwe` per docs/07-rust-port-architecture.md#3.3.

## Behavior notes

1. `kCongestionControllerMinBitrate` is 5000 bps (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt:31).
2. `kBitrateWindow` is 1 second (BweDefines.kt:33). Its only use is the sanity check in AimdRateControl.kt:142.
3. `RateControlInput` is a mutable data class with `bwState: BandwidthUsage` and `estimatedThroughput: Bandwidth?`; `copy(source)` transfers fields in place, so callers reuse instances instead of allocating (BweDefines.kt:38-54). In GoogCC2 the instances are short-lived locals (DelayBasedBwe.kt:132, 202).
4. The classic `RateControlInput.java` carries an extra noise-variance field that this type does not have (RateControlInput.java:20-26 vs BweDefines.kt:38-41).
5. `BandwidthUsage` has exactly `kBwNormal`, `kBwUnderusing`, `kBwOverusing` (BweDefines.kt:59-64).

## Rust design

Put these in `bridge::bwe::defines` (docs/07 section 3.3). `BandwidthUsage` becomes `#[derive(Clone, Copy, PartialEq, Eq)] enum BandwidthUsage { Normal, Underusing, Overusing }`. `RateControlInput` becomes `struct RateControlInput { bw_state: BandwidthUsage, estimated_throughput: Option<Bandwidth> }`, plain by-value; the mutable `copy` disappears because Rust moves cheaply. Constants become `pub const` items. Keep this module separate from the classic `remotebitrateestimator` port types; the two enums have the same variants but different producers.

## Performance opportunities

None applies. This file defines constants and two small types; it runs no loop and allocates nothing (BweDefines.kt:26-64). Checklist items 1-6 of docs/10-performance-playbook.md#5 have no hot-path surface here.

## Tests and fixtures

No dedicated upstream test exists for this file. Its behavior is pinned by `AimdRateControlTest.kt`, which constructs `RateControlInput` values and asserts the constants' effects (AimdRateControlTest.kt:73, 84, 115). Port that suite; no fixture needed.

## Open questions

none
