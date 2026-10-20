---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt
lang: kt
loc: 65
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [RTCP, transport-cc]
rust_crates: []
perf_items: 1
tests_to_port:
  - "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt"
  - "jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
---

## Purpose

Two declarations in one file. `LossListener` is the callback interface for packet-loss notifications. `LossTracker` is its concrete implementation: two sliding-window rate counters that produce the endpoint's incoming and outgoing loss statistics.

## In the system

Producers of events: the sender-side `TransportCcEngine` base class holds the listener list and notifies per transport-cc report (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt:27,48-60; fired from [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]), and the receive-side `TccGeneratorNode` keeps its own list (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt:73,100-113,131,143). The consumer is `EndpointConnectionStats`, which owns one `LossTracker` for each direction (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt:83-84); `Transceiver` wires them to receiver and sender (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:157-158). Snapshots feed the endpoint connection statistics (EndpointConnectionStats.kt:97-98).

## Behavior notes

1. `LossTracker` uses two `RateTracker`s with a 60-second window and 1-second buckets (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/LossListener.kt:23-25).
2. `packetReceived(previouslyReportedLost)` counts one received packet, and subtracts one from the loss counter when the packet had been reported lost earlier (LossListener.kt:27-33).
3. `packetLost(numLost)` adds the count, so the lost counter can go up in batches (LossListener.kt:35-38).
4. `getSnapshot()` returns the accumulated 60-second counts of both counters; all three methods are `@Synchronized` (LossListener.kt:40-44).
5. The JSON snapshot keys are `packets_lost` and `packets_received` (LossListener.kt:46-54). These surface in endpoint statistics output.
6. The interface itself has two methods: `packetReceived(previouslyReportedLost: Boolean)` and `packetLost(numLost: Int)` (LossListener.kt:62-65). Upstream notes it overlaps the `BandwidthEstimator` API but serves callers with less information (LossListener.kt:60-61).

## Rust design

`trait LossListener { fn packet_received(&mut self, previously_reported_lost: bool); fn packet_lost(&mut self, n: i64); }` in `bridge::pipeline`. `LossTracker { lost: RateTracker, received: RateTracker }` ports `RateTracker` (60 s window, 1 s buckets) as its own util. Because both producers (engine, generator node) and the tracker live on the same endpoint task under R-mx-006 ordering, the port stores `Vec<Box<dyn LossListener + Send>>` per producer and calls it with `&mut` directly; the `@Synchronized` flags and the `synchronized(this)` iteration in the engine disappear (docs/07-rust-port-architecture.md#4). Snapshot keys stay `packets_lost`/`packets_received` byte-for-byte for the stats surface (R-mx-010 consumers).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) no allocation per event (counter updates). (2) No data copies. (3) Upstream takes a monitor lock per notification and per snapshot (LossListener.kt:27-44; ClassicTransportCcEngine.kt:136-140,169-173); single-task ownership removes all three. (4) No syscalls. (5) At 10x, event rate is one per feedback report, not per packet; locks are the only cost. (6) S3.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-task listener dispatch without synchronization | Removes 2-3 lock acquisitions per transport-cc report per endpoint | low | docs/10#2 S3: per-endpoint ordered processing already serializes producers and consumer |

## Tests and fixtures

No dedicated upstream test for `LossTracker`; coverage comes from the two listed suites. `TransportCcEngineTest` asserts listener counts across received/lost/after-lost sequences (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/TransportCcEngineTest.kt:33-57,89-92). `EndpointConnectionStatsTest` covers the snapshot surface. Port a direct Rust unit test for the 60-second window decay (unverified upstream behavior — the `RateTracker` record owns the detail).

## Open questions

- The receive-side `TccGeneratorNode` loss semantics (what it reports as lost, at TccGeneratorNode.kt:131,143) belong to that record; link resolves when written.
