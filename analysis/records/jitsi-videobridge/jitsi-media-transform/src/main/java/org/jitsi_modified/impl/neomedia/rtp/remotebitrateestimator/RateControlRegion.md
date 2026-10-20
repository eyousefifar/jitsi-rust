---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlRegion.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlRegion.java
lang: java
loc: 28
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
---

## Purpose

Enum of the rate controller's position relative to the estimated path maximum: near max, above max, or unknown. Lineage: `webrtc/modules/remote_bitrate_estimator/include/bwe_defines.h` (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RateControlRegion.java:18-23).

## In the system

Only `AimdRateControl` uses it. It selects additive increase near the max and multiplicative increase when the max is unknown (AimdRateControl.java:154-184). See the linked record for the state transitions.

## Behavior notes

1. Values: `kRcNearMax`, `kRcAboveMax`, `kRcMaxUnknown` (RateControlRegion.java:23-28).
2. `kRcAboveMax` is never assigned anywhere in this tree. Only NearMax and MaxUnknown are ever set; the multiplicative branch comments that it covers both `kRcMaxUnknown || kRcAboveMax` (AimdRateControl.java:160, 175-184, 212). The value is dead but part of the enum's shape.

## Rust design

`enum RateControlRegion { NearMax, AboveMax, MaxUnknown }` with `#[derive(Copy, Clone, PartialEq, Eq)]`. Keep `AboveMax` for parity with the enum's shape and the commented branch of fact 2; clippy will flag the unused variant, so allow it explicitly. Faithful port; no behavior change.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): a fieldless enum; zero allocations, copies, locks, syscalls; no cost at 10x. Techniques: none applies.

## Tests and fixtures

No upstream test covers this file (unverified absence, grep of the test tree). It is exercised through the `AimdRateControl` tests named in the linked record. No dedicated test or fixture needed.

## Open questions

none
