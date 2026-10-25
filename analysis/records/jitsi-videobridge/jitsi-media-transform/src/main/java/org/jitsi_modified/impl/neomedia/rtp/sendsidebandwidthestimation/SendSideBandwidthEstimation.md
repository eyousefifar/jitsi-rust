---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java
lang: java
loc: 882
kind: source
priority: 0
target: bridge
subsystem: media.estimation
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [REMB]
rust_crates: [tracing, rand]
perf_items: 3
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/remotebitrateestimator/RemoteBitrateEstimatorAbsSendTime.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/config/SendSideBandwidthEstimationConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---
## Purpose

The loss-based half of the classic `GoogleCc` engine. It is a Java port of webrtc's `send_side_bandwidth_estimation.cc` (commit `7ad9e661`, 2018) implementing draft-ietf-rmcat-gcc-01: it accumulates per-packet loss reports, computes a fraction loss, and adjusts the current bitrate with fixed thresholds and intervals (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/SendSideBandwidthEstimation.java:27-35). It also holds the receiver-side estimate (`bwe_incoming_`) that caps everything.

## In the system

docs/02-media-plane.md#5 places this stack in the `GoogleCc` engine; the estimate it produces is what the REMB path sends and what the allocator later consumes under R-mx-004 threshold semantics (docs/02-media-plane.md:161-169). The only constructor call is `GoogleCcEstimator`, which owns it as the loss-based part, pushes min/max via observables, and calls it on every packet arrival, loss, feedback completion, and RTT update (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:40-47, 61-64, 83-100). The estimate is read through `getCurrentBw` (GoogleCcEstimator.kt:102), which `RemoteBandwidthEstimator.createRemb` turns into the REMB packet value sent toward senders (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt:130-144) — docs/02-media-plane.md#5 item 4 (docs/02-media-plane.md:166).

Two driver contexts, same as the delay-based half: (a) the receive-pipeline `RemoteBandwidthEstimator` node, which reports every arrival but never a loss, so the loss path stays idle there and only the REMB-trust and cap logic runs (RemoteBandwidthEstimator.kt:64-66, 109-117); (b) `RtpSenderImpl`'s `ClassicTransportCcEngine`, where TCC feedback drives arrivals, losses, and `feedbackComplete` (jitsi-videobridge:.../RtpSenderImpl.kt:124; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:132, 161, 183). Almost every method is `synchronized` on `this`; the inner `Statistics` class synchronizes on the outer object (SendSideBandwidthEstimation.java:298, 434, 682, 705, 833). Thresholds come from `SendSideBandwidthEstimationConfig` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/config/SendSideBandwidthEstimationConfig.kt:27-122). The GoogCC2 stack has a separate Kotlin class of the same name; do not confuse them (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/SendSideBandwidthEstimation.kt).

## Behavior notes

1. Fixed intervals: increase window 1000 ms, decrease gate 300 ms + RTT, start phase 2000 ms, loss-report floor 20 packets, feedback interval 1500 ms, packet-report timeout 1.2 x 1500 ms, feedback timeout 3 x 1500 ms, timeout re-arm 1000 ms; default bounds 10 kbps min and 1 Gbps max (SendSideBandwidthEstimation.java:40-88).
2. At construction, per-instance experiment rolls using one process-wide `Random`: with probability `lossExperimentProbability` the experimental loss/bitrate thresholds are used, otherwise the defaults (SendSideBandwidthEstimation.java:91-93, 222-241). A separate roll enables the timeout experiment (SendSideBandwidthEstimation.java:238-241). Default probabilities are 0, so both experiments are off (jitsi-videobridge:jitsi-media-transform/src/main/resources/reference.conf:31, 38-40). Default thresholds: low 0.02, high 0.1, bitrate threshold 100 kbps (reference.conf:25-28).
3. Loss accounting: `reportPacketArrived(now, previouslyReportedLost)` either cancels one Q8 lost packet (only while the accumulator is >= 256) or files an arrival as `updateReceiverBlock(0, 1)`; `reportPacketLost` files `updateReceiverBlock(256, 1)` (SendSideBandwidthEstimation.java:408-429, 468-476).
4. `updateReceiverBlock` stamps `last_feedback_ms_` and the first report time, accumulates `lost_Q8 += fraction * packets` and `expected += packets`, returns early below 20 expected packets, then sets `last_fraction_loss_ = lost_Q8 / expected` (0..256), resets both accumulators, and stamps `last_packet_report_ms_` (SendSideBandwidthEstimation.java:434-466).
5. Start-phase REMB trust: with zero measured loss, within 2000 ms of the first report, and `bwe_incoming_ > bitrate_`, jump straight to the capped receiver estimate and reset the min history to one record (SendSideBandwidthEstimation.java:269-311).
6. Min history: drop entries older than 1000 ms (+1 ms precision slack), pop back entries whose bitrate is >= current, push one `(now, bitrate_)` record; the increase step uses the window minimum (SendSideBandwidthEstimation.java:478-499, 343).
7. `updateEstimate(now)`: with a fresh packet report (< 1800 ms), loss = `last_fraction_loss_ / 256`. Below the bitrate threshold or loss <= 2%: increase to `min_history_first * 1.08 + 0.5`, plus 1000 bps. Above the threshold with loss in (2%, 10%]: hold. With loss > 10%: decrease once per 300 ms + RTT per new fraction-loss sample, to `bitrate * (512 - last_fraction_loss_) / 512` (SendSideBandwidthEstimation.java:321-381). At exactly the bitrate threshold neither branch runs (the `else if` requires strictly greater) (SendSideBandwidthEstimation.java:332, 353).
8. Timed-out reports: statistics record a timeout; if feedback is also stale (> 4500 ms) and the timeout re-arm (1000 ms) passed and the experiment is on, multiply the field `bitrate_` by 0.8 and reset the loss accumulators (SendSideBandwidthEstimation.java:383-403).
9. The final line of `updateEstimate` writes `setBitrate(capBitrateToThresholds(bitrate))` using the local captured at entry, not the just-decayed field, so the 0.8 timeout decay is overwritten unless the cap itself lowers the value (SendSideBandwidthEstimation.java:300, 394, 405).
10. `capBitrateToThresholds` clamps to `bwe_incoming_` only when it is positive, then to configured max, then to configured min (SendSideBandwidthEstimation.java:278-293). `updateReceiverEstimate(bw)` stores `bwe_incoming_ = bw` as-is and re-caps the current bitrate (SendSideBandwidthEstimation.java:501-518). `GoogleCcEstimator` feeds it the delay-based estimate raw, including the -1/0 "invalid" sentinels, which disable the cap (GoogleCcEstimator.kt:83; jitsi-videobridge:.../RemoteBitrateEstimatorAbsSendTime.java:351-367).
11. `setMinMaxBitrate` floors the min at 10 kbps; a non-positive max resets to 1 Gbps; otherwise max is at least the min (SendSideBandwidthEstimation.java:520-535).
12. RTT: stored on `onRttUpdate`; `getRttMs` substitutes 100 ms with a warning when unset, and caps at 1000 ms with a warning (SendSideBandwidthEstimation.java:580-604).
13. Read APIs: `getLatestEstimate` (`bitrate_`), `getLatestREMB` (`bwe_incoming_`), `getLatestFractionLoss` (0..256) (SendSideBandwidthEstimation.java:541-570); `GoogleCcEstimator.getStats` publishes all three plus the loss-region durations (GoogleCcEstimator.kt:104-121).
14. `reset(startBitrate)` clears all loss state and history, keeps thresholds and the experiment flag, and sets the start bitrate (SendSideBandwidthEstimation.java:246-264).
15. `Statistics` tracks cumulative time in `LossFree` (<2%), `LossLimited` (2-10%), `LossDegraded` (>10%), plus per-state loss/bitrate summaries and a gated time-series point; its `update(nowMs)` overload derives the timeout flag itself (SendSideBandwidthEstimation.java:618-702, 729-786, 862-881).

## Rust design

One struct `SendSideBandwidthEstimation` with `&mut self` methods, owned by the estimator that composes it. No async, no I/O. Keep the webrtc field set verbatim (`i64` bps, `i64` ms timestamps); sentinels (-1 timestamps, negative `bwe_incoming_`) stay as plain integers because their propagation semantics are load-bearing (fact 10).

- Loss accounting is exact integer Q8 arithmetic; keep the 20-packet floor and the >= 256 guard on cancellation (facts 3-4).
- Min history: `VecDeque<(i64, i64)>` with capacity retained across calls; entries are `Copy`, so no per-update allocation replaces the `BitrateHistoryRecord` object (fact 6).
- Experiments: thresholds live in a config struct read once at startup (keys `jmt.bwe.send-side.*` with the legacy fallback names, SendSideBandwidthEstimationConfig.kt:61-66). Rolls use a per-instance `rand` RNG; upstream's shared `Random` has no observable cross-instance contract because default probabilities are 0 (fact 2).
- Concurrency: replace every `synchronized` with single ownership on the endpoint's ordered task (R-mx-006, docs/02-media-plane.md:226-229). The only writer outside the packet path is config (`setMinMaxBitrate` from the observables in GoogleCcEstimator.kt:40-47); deliver it as an ordered message, as in the delay-based half's record.
- Statistics: replace `LongSummaryStatistics`/`IntSummaryStatistics` with running min/max/sum/count tuples; keep the loss-region taxonomy and the gated `tracing` time-series output (fact 15).
- Port fact 9's overwrite behavior as-is, and record it: "fixing" it would change estimate trajectories on stale-feedback streams and the experiment is disabled by default anyway.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) per arrival: zero allocations in the report path, but on the REMB path `updateEstimate` runs per packet (RemoteBandwidthEstimator.kt:117; GoogleCcEstimator.kt:91-95) and allocates one `BitrateHistoryRecord` per call (fact 6), plus `SummaryStatistics` per state transition (fact 15). Both go to zero. (2) No payload copies; scalars only. (3) Three synchronized methods per arrival (`updateReceiverEstimate`, `reportPacketArrived`, `updateEstimate`) on the REMB path; removed by ownership. (4) No syscalls. (5) At 10x scale, per-endpoint state is a few hundred bytes; the first thing to strain is per-packet `updateEstimate` churn, which upstream already flags with a rate-limit TODO (GoogleCcEstimator.kt:92). (6) Techniques: S3 (single-owner hot path) and S1-style reuse; S7 batching is noted but rejected below for parity.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-owner `&mut self` on the endpoint task; config changes as ordered messages | Removes up to three lock acquire/release per packet on the REMB path | low | All callers already run on the endpoint's ordered queue; the monitor defends nothing (docs/10#2 S3, R-mx-006) |
| `VecDeque<(i64,i64)>` min history with retained capacity; entries by value | Zero heap allocation per `updateEstimate` call (upstream: one record per call, per packet on the REMB path) | low | Fixed-shape per-item temporaries on the hot path are pure waste (docs/10#5 item 1) |
| Running min/max/sum tuples in `Statistics` instead of boxed summary objects per transition | Removes per-transition allocations in stats collection | low | Same first-principles reason; transitions are rare, but the pattern generalizes (docs/10#5 item 1) |

Rejected: batching `updateEstimate` onto a timer tick (S7). It would change when loss reactions fire relative to feedback, which is wire-visible through REMB timing. Keep per-`feedbackComplete` semantics exactly; upstream's own TODO (GoogleCcEstimator.kt:92) shows they know, and parity wins.

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimationTest.kt`: the bottleneck simulation asserts the composed estimator converges within the expected band (BandwidthEstimationTest.kt:217-243). In Rust, add unit tests for: loss accumulation and the 20-packet floor (facts 3-4), the three loss regions and the exact-threshold gap (fact 7), min-window aging (+1 ms slack) and back-popping (fact 6), REMB trust in the start phase (fact 5), the cap order receiver-then-max-then-min (fact 10), and the RTT clamp (fact 12). The `bandwidthestimation2` test suite covers the other class and does not apply here. No wire fixtures needed; this is pure logic.

## Open questions

1. Fact 9: the timeout-experiment decay writes the field but line 405 overwrites it with the capped entry-local value, so the decay looks ineffective. The GoogCC2-era C++ may have the same shape. blocked: needs the pinned webrtc `send_side_bandwidth_estimation.cc` revision, which is not under `reference/` (reference/webrtc is webrtc-rs); default stands — reproduce the overwrite.
2. `Statistics.update(nowMs)` computes `currentStateHasTimedOut` as `time_since_packet_report_ms < 1.2 * 1500`, which is true when reports are fresh — the opposite of its name and Javadoc (SendSideBandwidthEstimation.java:684-691 vs 694-701). The stats durations published via `getStats` may be inverted as a result. resolved: parity — reproduce upstream verbatim and note the inversion in code (the Javadoc-vs-code divergence is confirmed at SendSideBandwidthEstimation.java:684-701: the flag is true while reports are fresh); it only feeds the statistics-state bookkeeping, no wire behavior.
3. `GoogleCcEstimator` calls `updateReceiverEstimate` with the raw delay-based estimate, including the -1 "invalid" sentinel, so `getLatestREMB` reports -1 until the delay estimator warms up (fact 10). Confirm nothing downstream compares REMB stats against 0 before porting the stats plumbing. resolved: confirmed — the only consumer of `latestREMB` outside the class is the debug-state field `latestDelayBasedEstimate` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/GoogleCcEstimator.kt:113), so a -1 value only surfaces in `/debug` output; no wire or stats threshold compares it against 0.
