---
id: lib-jitsi-meet:modules/detection/VADReportingService.ts
repo: lib-jitsi-meet
path: modules/detection/VADReportingService.ts
lang: ts
loc: 269
kind: source
priority: 2
target: client
subsystem: client.detection
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/detection/TrackVADEmitter.ts]]"
  - "[[lib-jitsi-meet:modules/detection/DetectionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts]]"
---
## Purpose

`VADReportingService` opens VAD emitters on several microphones at once, averages each device's VAD scores over a caller-supplied interval, and publishes the per-device report (lib-jitsi-meet:modules/detection/VADReportingService.ts:38-56).

## In the system

Standalone; creates its own `TrackVADEmitter` per device at the fixed 4096 sample rate (lib-jitsi-meet:modules/detection/VADReportingService.ts:18, 105-115). Emits `VAD_REPORT_PUBLISHED` per completed interval.

## Behavior notes

1. Device contexts are keyed by `deviceId` in a map; each context holds its emitter, score array, and accumulated time (lib-jitsi-meet:modules/detection/VADReportingService.ts:54-56, 167-169).
2. Device acquisition follows the same tolerant pattern as `ActiveDeviceDetector`: `allSettled` over per-device GUM promises, failures logged and skipped (lib-jitsi-meet:modules/detection/VADReportingService.ts:100-137).
3. `destroy` destroys every emitter and clears the map (lib-jitsi-meet:modules/detection/VADReportingService.ts:149-158).

## Rust design

No port. Client behavior reference. A native multi-device VAD probe replaces the per-device `ScriptProcessorNode` chain; see the emitter record for the buffering contract.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Native multi-device capture probes (docs/10 C1) | One native pipeline for N devices instead of N JS audio graphs | Fallback parity for event payloads | docs/10-performance-playbook.md#3; N devices multiply the per-callback JS cost |

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

1. The default `intervalDelay` value used by the only caller. Resolve by grepping the jitsi-meet app tree for `createVADReportingService`. blocked: no react caller found (grep); the caller may be feature-gated — resolve in the client workstream
