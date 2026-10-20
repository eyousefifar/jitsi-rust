---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlInput.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlInput.java
lang: java
loc: 58
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/AimdRateControl.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/BandwidthUsage.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/BweDefines.kt]]"
---

## Purpose

Mutable value object carrying one rate-control sample: the bandwidth-usage state, the incoming bitrate in bps, and the noise variance. Lineage: `webrtc/modules/remote_bitrate_estimator/include/bwe_defines.h` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlInput.java:20-26).

## In the system

Two reused instances exist by design, both to avoid per-packet allocation: `RemoteBitrateEstimatorAbsSendTime.input`, refreshed before each `AimdRateControl.update` (RemoteBitrateEstimatorAbsSendTime.java:100-109, 304-308), and `AimdRateControl.currentInput`, the pending slot consumed by `changeBitrate` (AimdRateControl.java:69-70, 465-476). `copy` performs the field-by-field transfer between them (RateControlInput.java:52-57).

## Behavior notes

1. Fields: `bwState` (BandwidthUsage), `incomingBitRate` (long, bps), `noiseVar` (double) (RateControlInput.java:28-32, 34-42).
2. The class is public-field mutable with a `copy` method; no validation exists (RateControlInput.java:52-57).
3. Both users construct it once and overwrite it; `AimdRateControl.reset` also rewrites its fields in place rather than allocating (AimdRateControl.java:390-392).

## Rust design

`#[derive(Copy, Clone)] struct RateControlInput { bw_state: BandwidthUsage, incoming_bit_rate: i64, noise_var: f64 }`. Plain assignment replaces `copy`. The reused-instance pattern of fact 3 disappears: a `Copy` value moves by value and costs nothing. Keep the struct in the same module as `AimdRateControl`. Faithful port; no behavior change.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the type exists only to move three scalars; with `Copy` there are zero allocations, zero heap copies, no locks, no syscalls, and no cost at 10x. Techniques: none applies.

## Tests and fixtures

No upstream test covers this file (unverified absence, grep of the test tree). It is exercised through the `AimdRateControl` tests named in the linked record. No dedicated test or fixture needed.

## Open questions

none
