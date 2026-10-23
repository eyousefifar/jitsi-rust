---
id: lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts
repo: lib-jitsi-meet
path: service/RTC/StandardVideoQualitySettings.ts
lang: ts
loc: 195
kind: source
priority: 2
target: client
subsystem: client.quality
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/RTC/TPCUtils.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/TPCUtils.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts]]"
---
## Purpose

The standard video quality configuration: lastN and bandwidth defaults, the simulcast layer layout, per-codec bitrate tables, complexity ordering, and the quality-level ladder.

## In the system

Consumed by `modules/RTC/TPCUtils.ts` (encoding construction), `modules/qualitycontrol/CodecSelection.ts` (complexity order), and `modules/connectivity/ConnectionQuality.ts`. Values depend on browser capability probes at import time.

## Behavior notes

1. Defaults: `ASSUMED_BANDWIDTH_BPS = -1` (bridge uses its own BWE), `DEFAULT_LAST_N = 25`, `LAST_N_UNLIMITED = -1` (lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts:7-15).
2. `SIM_LAYERS` defines rid `1/2/3` with scale factors 4.0/2.0/1.0 (lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts:18-31).
3. `STANDARD_CODEC_SETTINGS` pins per-codec `maxBitratesVideo` (e.g. vp8 ultraHd 6000000, vp9 ultraHd 5000000, h264 ultraHd 8000000, av1 ultraHd 4000000) and K-SVC vs simulcast selection from browser probes (lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts:48-101).
4. `VIDEO_CODECS_BY_COMPLEXITY` orders camera codecs AV1 > VP9 > VP8 and desktop VP9 > VP8 > AV1 for CPU downgrade (lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts:108-119).
5. `VIDEO_QUALITY_LEVELS` maps heights 2160..0 to quality levels ultraHd/fullHd/high/standard/low/none and drives spatial layer count (lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts:130-171).

## Rust design

Port all tables as const data in the client Rust core (or a shared config crate). The tables are exactly the values the TPCUtils.spec oracle pins; a Nitro-native media configuration module needs them (docs/05). The bridge team reads the same bitrates to sanity-check incoming layer budgets (doc 02).

## Performance opportunities

None applies. Constant tables; the browser probes run once (docs/10-performance-playbook.md#5).

## Tests and fixtures

Covered by `modules/RTC/TPCUtils.spec.ts` end to end. Extract the tables into `analysis/fixtures/sdp/encodings/` with that spec.

## Open questions

none.
