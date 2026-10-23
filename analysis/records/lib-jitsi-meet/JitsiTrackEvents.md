---
id: lib-jitsi-meet:JitsiTrackEvents.ts
repo: lib-jitsi-meet
path: JitsiTrackEvents.ts
lang: ts
loc: 67
kind: source
priority: 2
target: client
subsystem: client.media
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["ForwardedSources", "SourceInfo presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/JitsiTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`JitsiTrackEvents` is the event-name enum of local and remote media tracks (lib-jitsi-meet:JitsiTrackEvents.ts:1-67).

## In the system

Pure data. `JitsiTrack` and `JitsiRemoteTrack` emit these names; `JitsiMeetJS` re-exports the enum under `events.track` (lib-jitsi-meet:JitsiMeetJS.ts:351).

## Behavior notes

1. Nine event names: `track.stopped`, `track.no_audio_input`, `track.no_data_from_source`, `track.audioLevelsChanged`, `track.audioOutputChanged`, `track.trackMuteChanged`, `track.owner_set`, `track.streaming_status_changed`, `track.videoTypeChanged` (lib-jitsi-meet:JitsiTrackEvents.ts:6-66).
2. `TRACK_AUDIO_LEVEL_CHANGED` carries the level in `[0, 1]` plus an optional internal second argument, the `TraceablePeerConnection` that measured the level; local tracks may omit it (lib-jitsi-meet:JitsiTrackEvents.ts:21-31).
3. `TRACK_STREAMING_STATUS_CHANGED` carries the source name and one of four bridge-driven states: `active`, `inactive` (low BWE or out of last-N), `interrupted` (network problem), `restoring` (lib-jitsi-meet:JitsiTrackEvents.ts:50-61). The state machine lives in the connectivity module; see `TrackStreamingStatus`.
4. `TRACK_OWNER_SET` fires only when SSRC rewriting is enabled and a new owner is assigned to a remote track (lib-jitsi-meet:JitsiTrackEvents.ts:44-47). This depends on the bridge's ssrc-rewriting capability (docs/04 colibri2 `<capability>`).

## Rust design

No port. Client behavior reference. The `inactive` and `interrupted` distinction tells the `bridge` crate what stock clients show users, so a conformance test can assert which state a given bridge behavior produces.

## Performance opportunities

None applies. The file holds constant strings; there is no data path (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

Upstream reference test: `JitsiTrackEvents.spec.ts` checks the exported constants (lib-jitsi-meet:JitsiTrackEvents.spec.ts). No new fixtures required by this file.

## Open questions

none
