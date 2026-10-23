---
id: lib-jitsi-meet:service/RTC/MediaType.ts
repo: lib-jitsi-meet
path: service/RTC/MediaType.ts
lang: ts
loc: 22
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/MediaType.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/SignalingLayer.ts]]"
---
## Purpose

String enum of the media types used in track and source naming.

## In the system

Consumed across the RTC and signaling layers; the source-name generator (`service/RTC/SignalingLayer.ts:33-37`) uses its first letter. Pure data.

## Behavior notes

1. Four values: `application`, `audio`, `desktop`, `video` (lib-jitsi-meet:service/RTC/MediaType.ts:6-21).
2. `audio` and `video` feed the source-name suffixes `-a0`/`-v0`, which are wire-visible in Jingle source names.

## Rust design

Behavior reference. Port as a two-variant media enum (audio/video) plus the application pseudo-type where the bridge channel needs it.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/RTC/MediaType.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
