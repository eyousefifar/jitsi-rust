---
id: lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts
repo: lib-jitsi-meet
path: modules/RTC/TPCUtils.spec.ts
lang: ts
loc: 3087
kind: test
priority: 2
target: client
subsystem: client.sdp
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/RTC/TPCUtils.spec.ts"]
fixtures_needed: ["sdp/encodings/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/TPCUtils.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:service/RTC/StandardVideoQualitySettings.ts]]"
---
## Purpose

The simulcast encoding oracle: verifies `ensureCorrectOrderOfSsrcs` and the per-codec, per-track-type, per-resolution encoding tables (bitrates, scalability modes, rid/scale factors) for AV1, VP9, H.264, and VP8.

## In the system

Karma unit test (3087 lines). The bulk is data-driven: for each codec and track kind (camera, desktop, low/high fps, p2p) it asserts the `encodings` array the client configures, and separate blocks cover overwritten settings, K-SVC vs simulcast, L3T3 modes, and suspended-JVB cases (lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts:211-2978). `mungeOpus` tests close the file (lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts:2980-3087).

## Behavior notes

1. `ensureCorrectOrderOfSsrcs` reorders `a=ssrc:` lines so each FID group's primary precedes its rtx, preserving all ssrcs, as one full-SDP string equality (lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts:14-208).
2. The default encoding tables are pinned per codec and track type, e.g. AV1 camera tracks produce the standard 3-layer layout driven by `SIM_LAYERS` and the codec bitrates from `STANDARD_CODEC_SETTINGS` (lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts:211-300; service/RTC/StandardVideoQualitySettings.ts:48-101).
3. Overwritten settings (maxBitratesVideo, scalabilityModeEnabled, useKSVC/useSimulcast) change the produced encodings predictably, including the stale-setting case (lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts:1859-2978).
4. `mungeOpus` applies stereo and maxaveragebitrate modifications to the opus fmtp line (lib-jitsi-meet:modules/RTC/TPCUtils.spec.ts:2980-3087).

## Rust design

The encoding decision table is exactly the data a Nitro-native media configuration module needs (docs/05). Port the tables as const data in the client Rust core; port `ensureCorrectOrderOfSsrcs` only if the Rust client builds offers.

## Performance opportunities

None applies to the test. In production the encoding table is evaluated per track configuration, negligible (docs/10-performance-playbook.md#5).

## Tests and fixtures

Extract the per-codec expected-encodings tables into `analysis/fixtures/sdp/encodings/` (JSON), then generate Rust assertions from them. This is the highest-value port in the client corpus: the tables encode what the bridge must tolerate.

## Open questions

none.
