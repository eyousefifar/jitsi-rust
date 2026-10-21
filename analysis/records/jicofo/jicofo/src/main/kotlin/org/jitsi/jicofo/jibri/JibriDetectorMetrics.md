---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetectorMetrics.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetectorMetrics.kt
lang: kt
loc: 79
kind: source
priority: 1
target: focus
subsystem: control.metrics
status: done
decision: port
risk: low
requirements: [R-fc-006]
touchpoints: []
rust_crates: [metrics, serde_json]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt]]"
---

## Purpose

Gauges for the jibri pools: total and available instance counts, separately for recording and SIP jibris, plus their export into the `/stats` JSON.

## In the system

Four long gauges are registered at class load (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetectorMetrics.kt:26-45). `JicofoServices` calls `updateMetrics` in the periodic metrics updater with both detectors (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/JicofoServices.kt:123); `getStats` calls `appendStats` on every `/stats` request (JicofoServices.kt:214).

## Behavior notes

1. Gauge names: `jibri_instances`, `jibri_instances_available`, `sip_jibri_instances`, `sip_jibri_instances_available`, all initialized to 0 (jicofo:.../JibriDetectorMetrics.kt:26-45).
2. `updateMetrics` sets total counts from `JibriDetector.instanceCount` and available counts from `getInstanceCount { it.status.isAvailable }`, skipping null detectors (lines 47-60).
3. `appendStats` writes a `jibri_detector` and `sip_jibri_detector` object with `count` and `available` into the stats root (lines 62-77).

## Rust design

Four `metrics` gauges in the `focus` crate, updated from the periodic stats task; `append_stats` becomes a serde_json object builder with the same keys. Null-detector handling: only set gauges when the detector exists.

## Performance opportunities

none applies: four gauge writes per metrics tick and four reads per `/stats` request.

## Tests and fixtures

Covered by the `/stats` integration test of the focus crate (same harness as the [jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleStats.kt] record). No dedicated upstream test; no fixture beyond the stats JSON snapshot.

## Open questions

none
