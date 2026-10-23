---
id: lib-jitsi-meet:JitsiTrackErrors.ts
repo: lib-jitsi-meet
path: JitsiTrackErrors.ts
lang: ts
loc: 92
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
  - "[[lib-jitsi-meet:JitsiTrackError.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiTrackErrors` is the string enum of media-track failure names. The `gum.*` values name getUserMedia failures; the `track.*` values name stream-shape failures detected after GUM (lib-jitsi-meet:JitsiTrackErrors.ts:1-5).

## In the system

Pure data. `JitsiTrackError` maps DOM error names onto these values (lib-jitsi-meet:JitsiTrackError.ts:73-115). `JitsiMeetJS` re-exports the enum under `errors.track` (lib-jitsi-meet:JitsiMeetJS.ts:341).

## Behavior notes

1. Twelve stable values: `gum.constraint_failed`, `gum.general`, `gum.not_found`, `gum.permission_denied`, `gum.screensharing_generic_error`, `gdm.screen_sharing_not_supported`, `gum.screensharing_user_canceled`, `gum.timeout`, `track.track_is_disposed`, `track.no_stream_found`, `track.no_stream_tracks_found`, `track.too_many_tracks_in_stream`, `gum.unsupported_resolution` (lib-jitsi-meet:JitsiTrackErrors.ts:11-76).
2. The screensharing-not-supported value is the one value with a `gdm.` prefix, not `gum.`; it names the getDisplayMedia failure path (lib-jitsi-meet:JitsiTrackErrors.ts:35-38).
3. Lines 79-92 re-export the same constants for backward compatibility with JavaScript callers. The values are identical.

## Rust design

No port. Client behavior reference. The names are user-visible analytics and UI switch values in stock clients, so a Rust test client that fakes GUM failures must use identical strings.

## Performance opportunities

None applies. The file holds constant strings; there is no data path (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference test: `JitsiTrackErrors.spec.ts` checks the exported constants (lib-jitsi-meet:JitsiTrackErrors.spec.ts). No new fixtures required by this file.

## Open questions

none
