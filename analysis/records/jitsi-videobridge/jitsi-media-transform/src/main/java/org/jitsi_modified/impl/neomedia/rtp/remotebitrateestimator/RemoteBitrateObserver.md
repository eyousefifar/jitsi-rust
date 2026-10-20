---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateObserver.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateObserver.java
lang: java
loc: 38
kind: source
priority: 0
target: bridge
subsystem: media.estimation
status: done
decision: drop
risk: low
requirements: []
touchpoints: [REMB]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
---

## Purpose

A one-method callback interface: `onReceiveBitrateChanged(Collection<Long> ssrcs, long bitrate)`. It was the push-style notification from the receive-side estimator to its owner when a new estimate existed (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateObserver.java:28-38).

## In the system

Nothing in the current tree implements or references it. Verified by grep over all of `reference/jitsi-videobridge`: the only mention is the file itself. The estimator it once served no longer accepts an observer: `RemoteBitrateEstimatorAbsSendTime`'s constructor takes only a `DiagnosticContext` and a `Logger` (jitsi-videobridge:.../RemoteBitrateEstimatorAbsSendTime.java:163-166). Estimates are now pulled: `GoogleCcEstimator` reads `latestEstimate` and feeds it to the loss-based controller on every packet arrival (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:83).

## Behavior notes

1. Single method `onReceiveBitrateChanged(ssrcs, bitrate)`; the Javadoc says it is called when a receive channel group has a new estimate, mirroring `webrtc/.../remote_bitrate_estimator.h` (RemoteBitrateObserver.java:20-37).
2. No implementation exists anywhere in the tree. The interface is dead code left behind by the pull-model refactor. Verified by grep.

## Rust design

Drop it. Reason: the upstream code itself abandoned this push interface when `RemoteBitrateEstimatorAbsSendTime` was refactored to be polled through `getLatestEstimate` (RemoteBitrateEstimatorAbsSendTime.java:351-367); no class in the repository implements it, so porting it would create an abstraction with zero call sites and no wire-visible behavior. The Rust classic engine keeps the pull model: the estimator struct exposes `latest_estimate() -> i64` (bps, -1 when invalid, matching the Java sentinel) and `GoogleCcEstimator` composes it exactly as GoogleCcEstimator.kt:83-95 does. If a push consumer is ever needed, a closure parameter at construction is enough; nothing in the corpus needs it.

## Performance opportunities

None applies. The file defines an interface with no implementations; it never runs. docs/10-performance-playbook.md#5 does not reach it.

## Tests and fixtures

No test covers this interface. The estimator it relates to is covered by `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt`, listed in the `RemoteBitrateEstimatorAbsSendTime` record. No fixtures needed.

## Open questions

none
