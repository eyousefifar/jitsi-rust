---
id: lib-jitsi-meet:JitsiMediaDevicesEvents.ts
repo: lib-jitsi-meet
path: JitsiMediaDevicesEvents.ts
lang: ts
loc: 30
kind: source
priority: 2
target: client
subsystem: client.media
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
  - "[[lib-jitsi-meet:JitsiMediaDevices.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiMediaDevicesEvents` is the event-name enum of `JitsiMediaDevices`. Three events cover the device lifecycle surface the library exposes (lib-jitsi-meet:JitsiMediaDevicesEvents.ts:1-30).

## In the system

Pure data. `JitsiMediaDevices` emits all three (lib-jitsi-meet:JitsiMediaDevices.ts:66, 91-93). `JitsiMeetJS` re-exports the enum under `events.mediaDevices` and exposes the singleton emitter as `mediaDevices` (lib-jitsi-meet:JitsiMeetJS.ts:349, 539).

## Behavior notes

1. `DEVICE_LIST_CHANGED` is `'mediaDevices.devicechange'` and carries the current `MediaDeviceInfo[]` array (lib-jitsi-meet:JitsiMediaDevicesEvents.ts:11).
2. `PERMISSIONS_CHANGED` is `'rtc.permissions_changed'`; it tracks granted or blocked camera and microphone permission on browsers without the Permissions API (lib-jitsi-meet:JitsiMediaDevicesEvents.ts:18).
3. `PERMISSION_PROMPT_IS_SHOWN` carries the environment type string (`chrome`, `react-native`, `android`, and others) while a permission prompt is on screen (lib-jitsi-meet:JitsiMediaDevicesEvents.ts:25-29).

## Rust design

No port. Client behavior reference. The names double as the event vocabulary a Rust-based headless client or test harness must reproduce when it fakes the device model.

## Performance opportunities

None applies. The file holds three constant strings; there is no data path (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference test: `JitsiMediaDevicesEvents.spec.ts` checks the exported constants (lib-jitsi-meet:JitsiMediaDevicesEvents.spec.ts). No new fixtures required by this file.

## Open questions

none
