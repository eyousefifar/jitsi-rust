---
id: lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.spec.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/ReceiveVideoController.spec.ts
lang: ts
loc: 91
kind: test
priority: 2
target: client
subsystem: client.quality
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/qualitycontrol/ReceiveVideoController.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/flags/FeatureFlags.ts]]"
---
## Purpose

Smoke test that the receive controller forwards receiver constraints to the RTC layer in the source-name format.

## In the system

Karma unit test over a mocked conference and RTC; the source-name signaling path is active via `FeatureFlags.init({})` (lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.spec.ts:63-91).

## Behavior notes

1. `setReceiverVideoConstraints` passes `{ onStageSources: ['A_camera_1', ...], selectedSources: ['A_camera_1'] }` through to `rtc.setReceiverVideoConstraints` unchanged (lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.spec.ts:80-89).
1. Structure (citation-gate pass, grep-verified): the file declares `MockConference` (ReceiveVideoController.spec.ts:21).

## Rust design

No separate port. The constraint message shape (source-name keyed) is covered by the bridge-channel records; the controller is thin forwarding glue.

## Performance opportunities

None applies. One call per user action (docs/10-performance-playbook.md#5).

## Tests and fixtures

Cover by the client Rust core forwarding test that the bridge-channel sender keeps `{ onStageSources, selectedSources }` verbatim.

## Open questions

none.
