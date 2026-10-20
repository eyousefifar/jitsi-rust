---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt
lang: kt
loc: 83
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [transport-cc, RTCP]
rust_crates: [serde_json]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/BandwidthProbing.kt]]"
---

## Purpose

The abstract seam of send-side congestion control. It defines the contract every transport-cc engine implements: RTCP feedback entry points, packet tagged/sent notifications, RTT updates, lifecycle, statistics, and two listener families (loss listeners and bandwidth listeners). The two production engines are the classic estimator wrapper and the GoogCC2 port.

## In the system

Implementors: `ClassicTransportCcEngine` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt:51-56) and `GoogCcTransportCcEngine` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:55-62). `RtpSenderImpl` owns exactly one engine, selects it from `BandwidthEstimatorConfig.engine`, and starts it (RtpSenderImpl.kt:121-132); it registers the engine as an RTCP event listener (RtpSenderImpl.kt:198) and delegates `addLossListener` (RtpSenderImpl.kt:285-287), bandwidth listener add/remove (RtpSenderImpl.kt:329-333), and statistics (RtpSenderImpl.kt:327, 359). `TccSeqNumTagger` drives the tagging hooks: `mediaPacketTagged` when a TCC sequence number is assigned, `mediaPacketSent` from an on-sent callback held through a weak reference (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt:55-57). `Transceiver` subscribes a `BandwidthListener` that forwards estimate changes to the endpoint event handler (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:149-155); `RembHandler` keeps its own list of the same interface (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt:37). `StatisticsSnapshot` feeds `TransceiverStats` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt:32). This file implements the seam of docs/02-media-plane.md:161-169 (R-mx-003).

## Behavior notes

1. Abstract class implementing `RtcpListener`; it owns a mutable `lossListeners` list (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt:26-27).
2. Abstract engine surface: `onRttUpdate(rtt)`, `rtcpPacketReceived`, `mediaPacketTagged` (called when a TCC sequence number is first assigned to a packet), `mediaPacketSent`, `getStatistics`, `addBandwidthListener`/`removeBandwidthListener`, `start`/`stop` (TransportCcEngine.kt:29-68).
3. `addLossListener` and `removeLossListener` are `@Synchronized` on the engine instance (TransportCcEngine.kt:48-60). The classic engine dispatches to the same list inside `synchronized(this)` per loss report (ClassicTransportCcEngine.kt:132-140).
4. Nested abstract `StatisticsSnapshot`: `toJson()` plus an open `unmatchedFeedback` counter defaulting to 0. Its KDoc defines the diagnostic meaning: a sustained flood of unmatched feedback reports means the estimator lost both its loss and delay signals, the earliest marker of a feedback-starvation saturation lock (TransportCcEngine.kt:70-78).
5. Nested interface `BandwidthListener` with the single method `bandwidthEstimationChanged(newValue: Bandwidth)` (TransportCcEngine.kt:80-82). The same interface is reused by `RembHandler` (RembHandler.kt:37).

## Rust design

A `trait TransportCcEngine: RtcpListener` in the `bridge` crate, synchronous, driven from the endpoint's sender task (R-mx-006). Keep the method set of fact 2; `Instant`/`Duration` parameters map to std types. Listener storage: the engine is owned by one task, so `loss_listeners: Vec<Box<dyn LossListener>>` and `bandwidth_listeners: Vec<Box<dyn BandwidthListener>>` need no mutex; add/remove run only at setup (transceiver construction, Transceiver.kt:149-155) and registration stays behind `&mut self`. `StatisticsSnapshot` becomes a trait or enum with a `to_json` producing the same keys, plus a required `unmatched_feedback: u64` (default 0) so the saturation diagnostic survives. The two implementations are separate records: [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]] and [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]; this record fixes only the seam.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) no allocations in this file. (2) no data touched. (3) every loss report takes the engine monitor twice in the classic path: once for dispatch (ClassicTransportCcEngine.kt:138-140), once per listener mutation; task ownership removes both. (4) no syscalls. (5) at 10x scale, loss reports scale with endpoints; monitor contention on one shared engine per sender stays local, so nothing breaks first here. (6) S3 applies (single-writer ownership).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Task-owned `Vec` listeners instead of monitor-protected list | Removes monitor acquire/release per loss report and per registration | low | docs/10#2 S3: per-endpoint ordered processing already serializes engine access; the lock defends against nothing |

## Tests and fixtures

Port `TransportCcEngineTest.kt` (worklist test of this file). It exercises the classic engine through this seam with a fake clock; the trait itself needs no separate fixture. See the [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]] record for the test's coverage list.

## Open questions

- Whether any production code removes a loss or bandwidth listener at runtime. Grep shows only registration sites (Transceiver.kt:149-155, RtpSenderImpl.kt:285-287). Resolve by grepping `removeLossListener`/`removeBandwidthListener` callers in `jvb` before deciding if the port needs runtime deregistration.
