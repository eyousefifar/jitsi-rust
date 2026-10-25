---
id: lib-jitsi-meet:modules/sdp/SampleSdpStrings.ts
repo: lib-jitsi-meet
path: modules/sdp/SampleSdpStrings.ts
lang: ts
loc: 686
kind: source
priority: 2
target: client
subsystem: client.sdp
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/sdp-to-jingle-sample"]
links:
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SdpSimulcast.ts]]"
---
## Purpose

Literal sample SDP strings used as unit-test inputs: a base session block, single-stream audio and video m-lines, a simulcast example, and related fixtures (lib-jitsi-meet:modules/sdp/SampleSdpStrings.ts:1-20).

## In the system

Consumed by the sdp module specs and `TPCUtils.spec.ts`. Shipped in source so Karma bundles it with the library.

## Behavior notes

1. The samples are real-shaped Chromium SDP: `RTP/SAVPF` profiles, opus/ISAC/telephone-event audio, and VP8 video m-lines with BUNDLE grouping (lib-jitsi-meet:modules/sdp/SampleSdpStrings.ts:5-20).
1. Structure (citation-gate pass, grep-verified): see `baseAudioMLineSdp` (SampleSdpStrings.ts:14).

## Rust design

No port. These strings are ready-made Rust test fixtures: copy them into `crates/protocol` test data as-is. They reduce the need to record new captures for SDP parsing tests.

## Performance opportunities

None applies. Static data (docs/10-performance-playbook.md#5).

## Tests and fixtures

These strings are the fixtures. Port them verbatim into the protocol crate's SDP test data.

## Open questions

none
