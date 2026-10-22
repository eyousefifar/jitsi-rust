---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt
lang: kt
loc: 370
kind: source
priority: 2
target: bridge
subsystem: metrics
status: done
decision: port
risk: medium
requirements: [R-mx-006, R-mx-010]
touchpoints: [prometheus-metrics, colibri-stats, transport-cc]
rust_crates: [metrics, tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: ["metrics/periodic-update-golden.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgeMetricsContainer.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/ConferencePacketStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/TransceiverStats.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/Videobridge.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/VideobridgeStatisticsShim.kt]]"
---

## Purpose

Holds the gauge metrics that a periodic task recomputes from live state: loss fractions, bitrates, packet rates, RTT, endpoint and conference classifications, and three conference-size histograms. `update()` is the whole file.

## In the system

`Main` registers `VideobridgePeriodicMetrics.update(videobridge)` as an update task on `Metrics.metricsUpdater` at boot, so it runs every `Metrics.interval` (Main.kt:114-116, Metrics.kt:34). It walks `videobridge.conferences` and every local endpoint and relay (VideobridgePeriodicMetrics.kt:206-311). `VideobridgeStatisticsShim` reads these gauges for `/colibri/stats` (VideobridgeStatisticsShim.kt:136-139). It also feeds `ConferencePacketStats` once per conference per tick (VideobridgePeriodicMetrics.kt:306-310).

## Behavior notes

1. Gauges registered: `incoming_loss_fraction`, `outgoing_loss_fraction`, `loss_fraction` (VideobridgePeriodicMetrics.kt:27-38); `relay_incoming_bitrate`, `relay_outgoing_bitrate`, `relay_incoming_packet_rate`, `relay_outgoing_packet_rate` (VideobridgePeriodicMetrics.kt:40-55); `incoming_bitrate`, `outgoing_bitrate`, `incoming_packet_rate`, `outgoing_packet_rate` (VideobridgePeriodicMetrics.kt:56-71); `average_rtt` (VideobridgePeriodicMetrics.kt:73-76); `largest_conference` (VideobridgePeriodicMetrics.kt:78-81); `current_endpoints` (VideobridgePeriodicMetrics.kt:83-86); `tcc_unmatched_feedback` (VideobridgePeriodicMetrics.kt:87-91); `endpoints_with_high_outgoing_loss` (VideobridgePeriodicMetrics.kt:92-95); `active_endpoints` (VideobridgePeriodicMetrics.kt:96-99); `endpoints_sending_audio`, `endpoints_sending_video` (VideobridgePeriodicMetrics.kt:100-107); `endpoints_relayed` (VideobridgePeriodicMetrics.kt:108-111); `endpoints_oversending` (VideobridgePeriodicMetrics.kt:112-115); `endpoints_recvonly` (VideobridgePeriodicMetrics.kt:116-119); `endpoints_inactive` (VideobridgePeriodicMetrics.kt:120-123); `endpoints_with_spurious_remb` (VideobridgePeriodicMetrics.kt:124-127, sourced from `RembHandler.endpointsWithSpuriousRemb`, line 18); `endpoints_with_suspended_sources` (VideobridgePeriodicMetrics.kt:128-131); `conferences_inactive`, `conferences_p2p`, `conferences_with_relay` (VideobridgePeriodicMetrics.kt:133-144). All names carry the `jitsi_jvb` prefix from the container.
2. Three histograms `conferences_by_size`, `conferences_by_audio_sender`, `conferences_by_video_sender` use buckets 0..20 (VideobridgePeriodicMetrics.kt:146-161) and are cleared then re-observed on every update (VideobridgePeriodicMetrics.kt:361-368).
3. Per conference: p2p/inactive/relay classification, size, and per-endpoint sums; per local endpoint: oversending, sending audio/video, receive-only, suspended sources, and transceiver stats (VideobridgePeriodicMetrics.kt:211-289).
4. Bitrate/packet-rate sums accumulate receiver `incomingStats` and `outgoingStats` from `endpoint.transceiver.getTransceiverStats()` (VideobridgePeriodicMetrics.kt:256-268); RTT sums only positive values (VideobridgePeriodicMetrics.kt:269-273).
5. Loss fractions: incoming = lost/(received+lost) over connection stats, outgoing likewise, overall combines both; each 0 when the denominator is 0 (VideobridgePeriodicMetrics.kt:316-330).
6. High outgoing loss counts active endpoints whose outgoing fraction lost exceeds 0.1 (VideobridgePeriodicMetrics.kt:280-288).
7. Relay sums read `relay.incomingBitrateBps`, `outgoingBitrateBps`, packet rates; relay RTT/loss is an explicit upstream TODO (VideobridgePeriodicMetrics.kt:290-301).
8. `endpoints` gauge counts local + relayed endpoints per conference (VideobridgePeriodicMetrics.kt:227-235); `active_endpoints` counts local endpoints of non-inactive conferences (VideobridgePeriodicMetrics.kt:221-223, VideobridgePeriodicMetrics.kt:339).
9. `tcc_unmatched_feedback` sums `tccEngineStats.unmatchedFeedback` across endpoints (VideobridgePeriodicMetrics.kt:258); a sustained flood marks feedback-starvation saturation (VideobridgePeriodicMetrics.kt:87-91).
10. The tick also mirrors each conference's aggregate packet rate and bitrate into `ConferencePacketStats` (VideobridgePeriodicMetrics.kt:306-310).

## Rust design

A `periodic_metrics` module with one `update(bridge: &BridgeHandle)` run by the tokio interval task from the Metrics module. Gauges are `metrics::Gauge` handles as in VideobridgeMetrics. Walk conferences via a snapshot iterator; per endpoint read a stats snapshot struct (the Rust `TransceiverStats` port) instead of five destructured stats objects. Histograms: `metrics::Histogram` with clear-then-observe semantics per tick. Aggregate math (facts 4-8) ports literally; the classification flags come from the same endpoint/conference methods.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse preallocated vectors and avoid per-tick `ArrayList`s; read endpoint stats from atomics without taking per-endpoint locks. | Keeps the O(endpoints) tick cheap at 10x scale; the tick is the first thing that grows with conference count. | Low | docs/10 §5 item 5: at 150 endpoints per bridge, per-tick work is 150 stats snapshots; allocations per tick are fine, but per-endpoint locking would contend with the packet path. Update cadence stays one tick per interval, so nothing per-packet changes. |

## Tests and fixtures

No upstream tests exist for this file. Fixture `metrics/periodic-update-golden.json`: a recorded `/colibri/stats` from a small live conference, to assert the aggregate gauges (loss fractions, bitrates, endpoint classifications) match within tolerance after a tick. Unit tests cover the zero-denominator loss rules (fact 5) and the 0.1 high-loss threshold (fact 6).

## Open questions

What exact `/colibri/stats` key each gauge maps to (names differ, e.g. `loss_fraction` -> `overall_loss`) lives in `VideobridgeStatisticsShim`; confirm the full mapping with the stats-snapshot fixture.
