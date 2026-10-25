---
id: lib-jitsi-meet:JitsiMediaDevices.ts
repo: lib-jitsi-meet
path: JitsiMediaDevices.ts
lang: ts
loc: 270
kind: source
priority: 2
target: client
subsystem: client.media
status: done
decision: adapt
risk: low
requirements: [R-cl-002, R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/util/Listenable.ts]]"
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
  - "[[lib-jitsi-meet:JitsiMediaDevicesEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiMediaDevices` is the public device facade: a `Listenable` singleton that re-emits device-list changes, tracks permission state, and forwards enumeration and audio-output control to `RTC` (lib-jitsi-meet:JitsiMediaDevices.ts:12-16).

## In the system

One instance is created at module load in `JitsiMeetJS` and exported as `mediaDevices` (lib-jitsi-meet:JitsiMeetJS.ts:128, 539). `init()` is called from `JitsiMeetJS.init` (lib-jitsi-meet:JitsiMeetJS.ts:385). All hardware access stays in `RTC`; this class adds the permission cache and Permissions API probing.

## Behavior notes

1. The permission cache stores `audio` and `video` booleans; `_handlePermissionsChange` emits `PERMISSIONS_CHANGED` only when a value actually changed, then re-enumerates devices on grant so device labels appear after permission (lib-jitsi-meet:JitsiMediaDevices.ts:56-76).
2. `init()` re-emits `RTCEvents.DEVICE_LIST_CHANGED` as `JitsiMediaDevicesEvents.DEVICE_LIST_CHANGED` and subscribes `RTCEvents.PERMISSIONS_CHANGED` (lib-jitsi-meet:JitsiMediaDevices.ts:82-98). It is idempotent through `_initialized` (lib-jitsi-meet:JitsiMediaDevices.ts:83-86).
3. Permissions API probing is best-effort: it resolves `false` when `navigator.permissions` is missing or a query rejects, and `onchange` handlers swallow parse errors (lib-jitsi-meet:JitsiMediaDevices.ts:100-151).
4. `isDevicePermissionGranted` answers from the cache first; otherwise it queries the Permissions API and requires every queried type to be granted, with any parse error counting as denied (lib-jitsi-meet:JitsiMediaDevices.ts:180-236).
5. `isMultipleAudioInputSupported` is false on Firefox below version 101 and on any iOS browser, true otherwise (lib-jitsi-meet:JitsiMediaDevices.ts:243-248). This gates multi-stream audio capture.
6. Enumeration and audio-output device changes are pure delegation to `RTC` (lib-jitsi-meet:JitsiMediaDevices.ts:158-160, 169-171, 255-269).

## Rust design

No port. Client behavior reference. For the Nitro workstream (docs/05), the permission-cache pattern is exactly what a native `device` module should own: one typed snapshot, change events only on diff, and re-enumeration on grant. The JS path above is the fallback semantics (R-cl-002).

## Performance opportunities

None applies. The hot path is `enumerateDevices`, which is already delegated to `RTC` and runs at event frequency, not per frame. Permission checks resolve from a two-entry cache (docs/10-performance-playbook.md#5 items 1-6).

## Tests and fixtures

No dedicated upstream unit test for this class alone. The Nitro device module should port the cache-diff semantics as unit tests in Rust. No new fixtures required by this file.

## Open questions

1. Whether `PERMISSION_PROMPT_IS_SHOWN` is emitted anywhere in the current tree. Grep found no emitter in this file; resolve by grepping `RTCUtils` for the event name. resolved: the constant exists (lib-jitsi-meet:JitsiMediaDevicesEvents.ts:29 with a spec assertion) but no emitter exists in the current tree (grep) — retained for API parity
