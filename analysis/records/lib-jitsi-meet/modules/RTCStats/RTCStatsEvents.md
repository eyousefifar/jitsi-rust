---
id: lib-jitsi-meet:modules/RTCStats/RTCStatsEvents.ts
repo: lib-jitsi-meet
path: modules/RTCStats/RTCStatsEvents.ts
lang: ts
loc: 138
kind: source
priority: 2
target: client
subsystem: client.stats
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
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`RTCStatsEvents` is the event-name enum emitted by the `RTCStats` module and used as stats-entry type labels toward the rtcstats server (lib-jitsi-meet:modules/RTCStats/RTCStatsEvents.ts:1-4).

## In the system

Pure data. `RTCStats` emits `RTC_STATS_PC_EVENT` and `RTC_STATS_WC_DISCONNECTED`; every other value names a stats entry type sent by `sendStatsEntry`. `JitsiMeetJS` re-exports under `events.rtcstats` (lib-jitsi-meet:JitsiMeetJS.ts:350).

## Behavior notes

1. Twenty event values. Client-lifecycle ones: `logs`, `conferenceStartTimestamp`, `stropheDisconnected`, `strophe.error`, `stropheReconnected`, `rtstats_pc_event`, `rtcstats_ws_disconnected` (lib-jitsi-meet:modules/RTCStats/RTCStatsEvents.ts:68, 100-130).
2. Media-state ones that mirror bridge-driven facts: `remoteSourceInterrupted`, `remoteSourceSuspended` (BWE suspension by the JVB), `remoteVideoDecoding` with `{stopped, participantId, ssrc}` (lib-jitsi-meet:modules/RTCStats/RTCStatsEvents.ts:71-89).
3. Transport/encoder ones: `iceRestartRequested`, `iceRestartApplied`, `jvbIceRestarted`, `cpuRestricted`, `codecChanged` with per-source codec, `audioMutedChanged`, `videoMutedChanged`, `screenshareToggled`, `dominantSpeakerChanged`, `getUserMediaError` with DOM error name, constraint, and devices (lib-jitsi-meet:modules/RTCStats/RTCStatsEvents.ts:10-63, 133-137).

## Rust design

No port. Client behavior reference. The `remoteSourceSuspended` and `remoteVideoDecoding` labels are the vocabulary a Rust conformance client should emit when the bridge suspends or breaks a stream, so rtcstats dumps stay comparable.

## Performance opportunities

None applies. Constant strings; no data path (docs/10-performance-playbook.md#5 items 1-6 are all trivially zero).

## Tests and fixtures

No dedicated upstream test. No new fixtures required.

## Open questions

none
