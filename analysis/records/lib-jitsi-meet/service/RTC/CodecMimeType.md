---
id: lib-jitsi-meet:service/RTC/CodecMimeType.ts
repo: lib-jitsi-meet
path: service/RTC/CodecMimeType.ts
lang: ts
loc: 41
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: [SDP]
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/CodecMimeType.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/sdp/SDPUtil.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts]]"
---
## Purpose

String enum of codec MIME subtype names used across SDP, codec selection, and settings.

## In the system

Consumed by `JitsiConference.ts`, `modules/sdp/SDPUtil.ts`, `modules/qualitycontrol/QualityController.ts`, and `modules/RTC/TPCUtils.ts`. Pure data.

## Behavior notes

1. Seven values: `av1`, `h264`, `opus`, `red`, `ulpfec`, `vp8`, `vp9` (lib-jitsi-meet:service/RTC/CodecMimeType.ts:10-40).
2. The lowercase strings are the SDP `a=rtpmap` subtype form, so they are wire-visible in offers and answers.

## Rust design

Behavior reference. Port as a Rust enum with exact strings in `crates/protocol` when modeling SDP payload mappings; the codec-preference tables (StandardVideoQualitySettings) key on these values.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/RTC/CodecMimeType.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
