---
id: lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.spec.ts
repo: lib-jitsi-meet
path: modules/connectivity/TrackStreamingStatus.spec.ts
lang: ts
loc: 886
kind: test
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/connectivity/TrackStreamingStatus.spec.ts"]
fixtures_needed: ["track-streaming-status/"]
links:
  - "[[lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:service/statistics/Events.ts]]"
---
## Purpose

Exhaustive test of the video freeze detector: the state machine that moves a remote track between ACTIVE, INACTIVE, RESTORING, and INTERRUPTED from `framesDecoded` stats.

## In the system

Karma unit test. A `MockStatistics` fan-out delivers connection-stats polls; a `MockTrack` mimics the track API; browser capability flags select the stats path versus the legacy RTC mute path (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.spec.ts:15-35, 264-347).

## Behavior notes

1. `_getNewStateForJvbMode` returns ACTIVE for muted video regardless of freeze state; RESTORING or INTERRUPTED for a frozen track in forwarded sources depending on the timeout; INACTIVE when frozen and not in forwarded sources (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.spec.ts:167-223).
2. A `framesDecoded` counter that restarts counts as decoding, not as frozen, and a restart back toward the previous value does not freeze (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.spec.ts:433-460).
3. A cross-session guard never freezes the JVB track while the P2P session is active and vice versa, and resets stall state on inactive-session polls (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.spec.ts:557-683).
4. End-to-end suites verify the full transitions: ACTIVE to RESTORING/INACTIVE on freeze, back to ACTIVE on frame resume, and staying ACTIVE while muted (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.spec.ts:743-884).

## Rust design

Port the detector as a per-source state machine fed by stats polls with a monotonic clock: `last_frames_decoded`, `last_frames_decoded_at`, `stats_track_frozen`, session-activity guard. Decision table ports directly; the browser legacy path does not (stats path only).

## Performance opportunities

None applies. O(1) per stats poll per track; the poll already exists (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the `_getNewStateForJvbMode`/`_getNewStateForP2PMode` decision tables, the counter-restart cases, the cross-session guards, and the two end-to-end suites to the client Rust core. Fixture `analysis/fixtures/track-streaming-status/` holds a framesDecoded poll series.

## Open questions

The exact freeze timeout constant lives in the source, not the spec; port it from the source when implementing.
