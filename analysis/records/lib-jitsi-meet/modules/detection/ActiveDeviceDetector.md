---
id: lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts
repo: lib-jitsi-meet
path: modules/detection/ActiveDeviceDetector.ts
lang: ts
loc: 105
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
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:JitsiTrackEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`getActiveAudioDevice()` opens every audio input on the system, watches audio levels for 3 s, and resolves with the first device that produces signal (lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts:15-25).

## In the system

Exposed as `JitsiMeetJS.getActiveAudioDevice` (lib-jitsi-meet:JitsiMeetJS.ts:359-361). Uses `RTC.obtainAudioAndVideoPermissions` per device and `Statistics.startLocalStats` to drive levels.

## Behavior notes

1. Activity threshold is `audioLevel > 0.008`, chosen because that is how `LocalStatsCollector` encodes "no input" (lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts:63-70).
2. The first active device wins: its stream is kept and the resolved promise carries `deviceId` and track label (lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts:70-76).
3. If nothing activates within 3000 ms the detector stops all streams and resolves with empty strings (lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts:80-87, 17).
4. Per-device GUM failures are logged and excluded via `allSettled`, never rejecting the overall promise (lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts:51-61).

## Rust design

No port. Client behavior reference. The Nitro capture module can implement the same probe natively; note the fallback resolves empty rather than rejecting, so UI flows must treat empty as "none found".

## Performance opportunities

None applies. One-shot diagnostic that runs only when the user requests device detection; the GUM cost dominates (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

none
