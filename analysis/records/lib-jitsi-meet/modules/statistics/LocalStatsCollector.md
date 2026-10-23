---
id: lib-jitsi-meet:modules/statistics/LocalStatsCollector.ts
repo: lib-jitsi-meet
path: modules/statistics/LocalStatsCollector.ts
lang: ts
loc: 187
kind: source
priority: 2
target: client
subsystem: client.stats
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:modules/webaudio/WebAudioUtils.ts]]"
  - "[[lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts]]"
---
## Purpose

`LocalStatsCollector` measures the local audio track's level through a WebAudio `AnalyserNode`: time-domain samples to audio level, smoothed between updates, pushed to a callback (lib-jitsi-meet:modules/statistics/LocalStatsCollector.ts:64-69).

## In the system

Created by `Statistics.startLocalStats` per local audio track when audio levels are enabled and supported.

## Behavior notes

1. Analyzer config: FFT size 2048, smoothing 0.8 (lib-jitsi-meet:modules/statistics/LocalStatsCollector.ts:8-14).
2. Level pipeline: `timeDomainDataToAudioLevel` computes RMS over the byte samples; `animateLevel` smooths toward the new value with a fixed step so the UI does not flicker (lib-jitsi-meet:modules/statistics/LocalStatsCollector.ts:29-56, 115-125).
3. Support is capability-based: `isLocalStatsSupported` checks `AudioContext` availability, and callers gate on it (`JitsiMeetJS.isCollectingLocalStats`) (lib-jitsi-meet:modules/statistics/LocalStatsCollector.ts:159-165; lib-jitsi-meet:JitsiMeetJS.ts:408-410).
4. The 0.008 "no input" threshold used elsewhere in detection comes from this collector's published scale (lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts:66-70).

## Rust design

No port. Behavior reference for the Nitro audio module: native capture already has the samples, so the RMS and smoothing run native-side and JS gets one number per interval (docs/10 C5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Native level metering (docs/10 C1/C5) | Removes per-interval Uint8Array allocation and JS math | Must reproduce the smoothing constant for UI parity | docs/10-performance-playbook.md#3; runs per audio frame interval per track |

## Tests and fixtures

Port `timeDomainDataToAudioLevel` and `animateLevel` as Rust unit tests with synthetic sample arrays. No new fixtures required.

## Open questions

none
