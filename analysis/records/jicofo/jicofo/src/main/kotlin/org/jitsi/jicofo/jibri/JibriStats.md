---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriStats.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriStats.kt
lang: kt
loc: 87
kind: source
priority: 1
target: focus
subsystem: control.metrics
status: done
decision: port
risk: low
requirements: [R-fc-009]
touchpoints: []
rust_crates: [metrics]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetectorMetrics.kt]]"
---

## Purpose

Counters and gauges for jibri session outcomes: failures per session type, no-instance failures, rate-limited starts, and the current count of active sessions per type.

## In the system

All metrics register at class load in `JicofoMetricsContainer` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriStats.kt:26-72). Callers: `JibriSession` increments failure counters on start failure and session failure (jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java:248, 304, 308); `BaseJibri` increments `startRequestRateLimited` on a rate-limited start (BaseJibri.kt:192).

## Behavior notes

1. Failure counters: `jibri_sip_failures`, `jibri_recording_failures`, `jibri_live_streaming_failures`, `jibri_no_instance_failures` (no instance available or all busy), `jibri_start_requests_rate_limited` (jicofo:.../JibriStats.kt:27-54).
2. Active-session gauges: `jibri_live_streaming_active`, `jibri_recording_active`, `jibri_sip_active` (lines 57-72). They are declared here but updated by `JibriSession` (see [jicofo:.../JibriSession.java] record, status transitions).
3. `sessionFailed(type)` routes by session type to the matching counter (lines 75-79); `noInstanceFailed` and `startRequestRateLimited` are direct increments (82-85).

## Rust design

Static `metrics` counters and gauges in the `focus` crate with identical names. Keep the type-to-counter routing behind one helper so the mapping in fact 3 stays single-sourced.

## Performance opportunities

none applies: counter increments on control-plane events only.

## Tests and fixtures

No dedicated upstream test. Covered by the focus crate metrics integration test (assert gauge/counter names appear in `/stats`); no fixture.

## Open questions

none
