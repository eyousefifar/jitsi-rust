---
id: lib-jitsi-meet:service/RTC/Resolutions.ts
repo: lib-jitsi-meet
path: service/RTC/Resolutions.ts
lang: ts
loc: 57
kind: source
priority: 2
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/Resolutions.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
---
## Purpose

A lookup table of named resolutions to width/height pairs.

## In the system

Consumed by `modules/connectivity/ConnectionQuality.ts` and `modules/RTC/RTCUtils.js`. Pure data.

## Behavior notes

1. Thirteen keys map numeric names (`180`..`2160`) and aliases (`4k`, `fullhd`, `hd`, `qhd`, `vga`) to `{ width, height }`; `4k`/`2160` share 3840x2160 and `qhd` maps to 960x540, not 1440p (lib-jitsi-meet:service/RTC/Resolutions.ts:1-54).

## Rust design

Behavior reference. If the client workstream needs it, port as a const match. The table has no server-side counterpart.

## Performance opportunities

None applies. Constant table (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream spec pins all 13 entries; port as a table test if ported at all.

## Open questions

none.
