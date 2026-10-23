---
id: lib-jitsi-meet:service/RTC/VideoType.ts
repo: lib-jitsi-meet
path: service/RTC/VideoType.ts
lang: ts
loc: 20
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
tests_to_port: ["service/RTC/VideoType.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:service/RTC/SignalingLayer.ts]]"
---
## Purpose

String enum of the local video track types.

## In the system

Consumed by the RTC and signaling layers; `BridgeVideoType` is the bridge-facing counterpart with the added `none` value. Pure data.

## Behavior notes

1. Three values: `camera`, `desktop`, `desktop_high_fps` (lib-jitsi-meet:service/RTC/VideoType.ts:9-19).
2. The value travels in presence SourceInfo (`videoType`) and in source names' video type advertisement, so it is wire-visible to other endpoints and to the focus.

## Rust design

Behavior reference. Same Rust treatment as BridgeVideoType: exact-string enum in the presence/SourceInfo schema.

## Performance opportunities

None applies. Pure constant data. It sits on no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream test `service/RTC/VideoType.spec.ts` pins the strings. No fixtures needed.

## Open questions

none.
