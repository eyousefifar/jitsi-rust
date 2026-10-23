---
id: lib-jitsi-meet:JitsiTrackError.ts
repo: lib-jitsi-meet
path: JitsiTrackError.ts
lang: ts
loc: 153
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
  - "[[lib-jitsi-meet:JitsiTrackErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
---
## Purpose

`JitsiTrackError` is the library's track-error class. It normalizes DOM `getUserMedia`/`getDisplayMedia` error names into `JitsiTrackErrors` values and builds user-facing messages (lib-jitsi-meet:JitsiTrackError.ts:41-46).

## In the system

Thrown by `RTC` and `RTCUtils` on GUM failure and by `JitsiMeetJS.createLocalTracksFromMediaStreams` for stream-shape errors (lib-jitsi-meet:JitsiMeetJS.ts:299, 304). `createLocalTracks` switches on `error.name` for analytics (lib-jitsi-meet:JitsiMeetJS.ts:250-271).

## Behavior notes

1. The DOM-name mapping: `NotAllowedError`, `PermissionDeniedError`, `SecurityError` map to `gum.permission_denied`; `DevicesNotFoundError`, `NotFoundError` to `gum.not_found`; `ConstraintNotSatisfiedError`, `OverconstrainedError` to resolution or constraint failures; everything else to `gum.general` (lib-jitsi-meet:JitsiTrackError.ts:73-115).
2. An `OverconstrainedError` on `minWidth`, `maxWidth`, `minHeight`, `maxHeight`, `width`, `height`, or `deviceId` is deliberately reported as `gum.unsupported_resolution`, including `deviceId`, so callers can retry and finally drop the deviceId constraint (lib-jitsi-meet:JitsiTrackError.ts:89-104).
3. The object constructor preserves the raw GUM error, requested constraints, and requested devices in `this.gum` for diagnostics; devices are copied (lib-jitsi-meet:JitsiTrackError.ts:61-71).
4. The string constructor form sets the name when the string is a known error value, else stores the text as the message with no name (lib-jitsi-meet:JitsiTrackError.ts:116-125). Any other argument type throws `'Invalid arguments'` (lib-jitsi-meet:JitsiTrackError.ts:127).
5. `getResolutionFromFailedConstraint` reads the legacy `mandatory` constraint map to report which resolution failed (lib-jitsi-meet:JitsiTrackError.ts:139-152).

## Rust design

No port. Client behavior reference. The mapping table is the interesting contract for the Nitro media module: a native GUM wrapper must classify OS-level capture errors into the same `gum.*` buckets so app analytics stay comparable (docs/05).

## Performance opportunities

None applies. Construction happens once per failed GUM call. No data path (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference tests live in `RTCUtils.spec.ts` and `JitsiMeetJS.spec.ts` error paths. Port the DOM-error-name-to-`gum.*` mapping table as a Rust unit test if the Nitro capture module lands. No new fixtures required.

## Open questions

none
