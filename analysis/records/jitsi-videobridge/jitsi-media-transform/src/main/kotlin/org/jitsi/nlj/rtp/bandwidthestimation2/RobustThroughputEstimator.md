---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimator.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimator.kt
lang: kt
loc: 233
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: [tracing]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimatorTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/AcknowledgedBitrateEstimatorInterface.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/NetworkTypes.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/LossBasedBweV2.kt]]"
---

## Purpose

Estimates the acknowledged (received) bitrate from a window of packet feedback, defending against reordering and delay spikes. It is a Kotlin port of libwebrtc `robust_throughput_estimator` (Chromium 138, branch-heads/7204) (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/RobustThroughputEstimator.kt:36-42). It implements `AcknowledgedBitrateEstimatorInterface` and is the default implementation of that factory (AcknowledgedBitrateEstimatorInterface.kt:39-45).

## In the system

`GoogCcNetworkController` creates the acknowledged-bitrate estimator through the factory with default settings (GoogCcNetworkController.kt:88), so the robust estimator is active in `GoogleCc2` (docs/02-media-plane.md#5 item 3; docs/07-rust-port-architecture.md#3.3 `bridge::bwe`). Every transport-feedback report is fed sorted by receive time (GoogCcNetworkController.kt:377), the resulting `bitrate()` is pushed as the acknowledged rate into `SendSideBandwidthEstimation.setAcknowledgedRate` (GoogCcNetworkController.kt:378-379), which forwards it to `LossBasedBweV2.setAcknowledgedBitrate` (SendSideBandwidthEstimation.kt:448-454). Settings defaults: window of at least 20 packets and 1 s, capped at 500 packets / 5 s, at least 10 packets for an estimate, `unackedWeight = 1.0` (AcknowledgedBitrateEstimatorInterface.kt:50-82).

## Behavior notes

1. Input contract: the feedback vector must be sorted by receive time (`require`, RobustThroughputEstimator.kt:51-52). Packets with infinite receive or send time are skipped (RobustThroughputEstimator.kt:53-63).
2. On insert, the packet's `priorUnackedData` is multiplied by `unackedWeight` (default 1.0, a no-op) and bubble-swapped backwards until the window is sorted, handling reordered feedback (RobustThroughputEstimator.kt:64-76).
3. If the newest packet's receive time is more than `kMaxReorderingTime = 1 s` before the window's last receive time, the window is cleared and `latestDiscardedSendTime` reset (severe reordering or clock jump) (RobustThroughputEstimator.kt:77-84).
4. Eviction (`firstPacketOutsideWindow`) removes from the front while the window exceeds 500 packets, exceeds 5 s span, or exceeds 20 packets while spanning more than 1 s. `latestDiscardedSendTime` tracks the largest send time evicted (RobustThroughputEstimator.kt:87-92, 201-218).
5. `bitrate()` returns `None` while the window holds fewer than `requiredPackets = 10` packets (RobustThroughputEstimator.kt:94-97).
6. Packet accounting: receive bytes count `size + priorUnackedData` for every packet; packets whose send time is older than `latestDiscardedSendTime` (reordered sends) are excluded from the send-rate side only (RobustThroughputEstimator.kt:112-150).
7. Rate correction: the receive side subtracts the first-received packet's size and the send side subtracts the last-sent packet's size, because each interval covers only the packets between its endpoints (the "N-1 packets" argument, RobustThroughputEstimator.kt:152-168).
8. Spike defense: the largest receive-time gap is replaced by the second-largest when computing `recvDuration` (floored at 1 ms), so one pause-and-burst does not collapse the estimate; the send duration is floored at 1 ms too (RobustThroughputEstimator.kt:170-190).
9. Result: when fewer than `requiredPackets` usable send times remain, only the receive rate is returned; otherwise `min(sendRate, recvRate)` (RobustThroughputEstimator.kt:183-192).
10. `peekRate()` is an alias of `bitrate()`; `setAlr` and `setAlrEndedTime` are no-ops for this estimator (unlike the fallback `AcknowledgedBitrateEstimator`) (RobustThroughputEstimator.kt:194-199).

## Rust design

`struct RobustThroughputEstimator { settings, window: VecDeque<PacketResult>, latest_discarded_send_time: Instant }` implementing the same `AcknowledgedBitrateEstimator` trait as the fallback estimator (AcknowledgedBitrateEstimatorInterface.kt:30-36). The `require(sorted)` precondition becomes a `debug_assert` plus documented contract; the controller already sorts (GoogCcNetworkController.kt:377). The bubble-swap insertion ports directly on the `VecDeque`. Store only the fields actually read (`receiveTime`, `sentPacket.sendTime`, `size`, `priorUnackedData`) in a compact window entry instead of whole `PacketResult`s; that is a safe representation change because nothing else observes the window. Keep `Option<Bandwidth>` as the return type. No async, no locks.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): runs once per transport-feedback report per endpoint, scanning at most 500 window entries. Allocations upstream: one `PacketResult` copy per insert (window stores the pushed value, RobustThroughputEstimator.kt:65) plus deque growth. Copies: packet metadata only, never payload. Locks/syscalls: none. At 10x scale: window is hard-capped at 500 entries; the O(n) scan is trivial. Mostly "none applies".

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Compact window entry (`{send_time, recv_time, bytes}`) with reserved capacity | Removes per-insert `PacketResult` copy and deque reallocation | low | Only four fields are ever read (RobustThroughputEstimator.kt:121-149); copying whole structs per packet feedback is waste (docs/10#5 item 1-2) |
| Keep `peekRate`/`bitrate` single-pass | none (matches upstream); documents O(n) bound | low | Upstream already computes in one pass (RobustThroughputEstimator.kt:99-192); record it so a future change does not add a hidden second scan |

## Tests and fixtures

Port `RobustThroughputEstimatorTest.kt`. It is pure logic over synthetic feedback vectors; no wire fixture is needed for acceptance (`fixtures_needed` empty). The tests must cover facts 3, 6-9 (reordering, gap replacement, min of rates), since this estimator feeds the loss-based estimator's ramp-up bounds.

## Open questions

- Whether the Jitsi stack ever instantiates the fallback `AcknowledgedBitrateEstimator` (settings.enabled=false path, AcknowledgedBitrateEstimatorInterface.kt:42-45) via config; only the default create call was observed (GoogCcNetworkController.kt:88). Resolve by grepping config plumbing when the `GoogCcFactory` record exists.
