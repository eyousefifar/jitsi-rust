---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/ConferencePacketStats.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/stats/ConferencePacketStats.kt
lang: kt
loc: 83
kind: source
priority: 1
target: bridge
subsystem: control.root
status: done
decision: port
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: ["stats/conference-packet-stats.json"]
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/Metrics.kt]]"
---

## Purpose

A 501-bucket histogram of bridge traffic by conference size. Each periodic update adds the conference's packet rate and bitrate into the bucket indexed by participant count, plus grand totals (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/stats/ConferencePacketStats.kt:24-53). It answers "how much traffic do conferences of size N carry", the input for capacity planning.

## In the system

`VideobridgePeriodicMetrics.update` calls `addValue(size, packetRate, bitrate)` once per conference per metrics interval (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/metrics/VideobridgePeriodicMetrics.kt:306-310). `Debug.java` renders `toJson` for the REST debug page (jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/rest/root/debug/Debug.java:402). The period comes from `Metrics.interval` (ConferencePacketStats.kt:31).

## Behavior notes

1. Buckets are 0..500 (`MAX_SIZE`); sizes above 500 clamp into bucket 500 (ConferencePacketStats.kt:34-38, 44).
2. Rates convert to counts by multiplying by the metrics period in seconds; bitrate converts to bytes (`/8`) (ConferencePacketStats.kt:45-46). So the numbers are cumulative packet/byte totals per size class, despite the JSON keys `packets`/`bytes` holding summed counts, not rates.
3. `addValue` touches four atomics per call (bucket packets, bucket bytes, totalPackets, totalBytes) (ConferencePacketStats.kt:48-51).
4. `toJson` emits arrays of length 501: `packets`, `bytes`, plus `total_packets` and `total_bytes` (ConferencePacketStats.kt:55-70).
5. A global singleton `stats` is the only instance (ConferencePacketStats.kt:75-76).

## Rust design

A `ConferencePacketStats` struct with `[AtomicU64; 501]` pairs (or a `Mutex<Vec<[u64; 501]; 2]>` since updates are one-per-interval, not per-packet). Keep the clamp at 500 and the JSON shape exactly (arrays of 501, key names `packets`, `bytes`, `total_packets`, `total_bytes`) because the debug JSON is a documented surface. Period is read once from the metrics config.

## Performance opportunities

none applies. Updated once per metrics interval per conference; not per-packet. Checklist items 1-6 do not engage.

## Tests and fixtures

No upstream unit test exists. Acceptance: a unit test driving `addValue` with a fake period and asserting bucket sums, clamping at 500, and the exact `toJson` shape. Fixture `stats/conference-packet-stats.json` is a golden of the JSON.

## Open questions

none.
