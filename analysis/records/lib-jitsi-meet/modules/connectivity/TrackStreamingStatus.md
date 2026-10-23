---
id: lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts
repo: lib-jitsi-meet
path: modules/connectivity/TrackStreamingStatus.ts
lang: ts
loc: 744
kind: source
priority: 2
target: client
subsystem: client.connectivity
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["ForwardedSources", "colibri websocket JSON"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiTrackEvents.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
---
## Purpose

`TrackStreamingStatusImpl` runs the per-remote-video-track state machine behind `TRACK_STREAMING_STATUS_CHANGED`: active, inactive (bridge stopped forwarding), interrupted (network or frozen), restoring (re-entered forwarded sources) (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:16-40, 74-77).

## In the system

One instance per remote video track, created by `JitsiConference`. Inputs: `FORWARDED_SOURCES_CHANGED`, `P2P_STATUS`, `USER_LEFT`, `LASTN_VALUE_CHANGED`, RTC track mute/unmute, signaling mute, and per-SSRC `framesDecoded` from `CONNECTION_STATS` (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:132-140).

## Behavior notes

1. JVB-mode transition table: muted (or lastN 0) forces ACTIVE; if the track plays, ACTIVE; if frozen while in forwarded sources, RESTORING, and INTERRUPTED once restoring exceeds its timeout; frozen while out of forwarded sources, INACTIVE; without freeze detection the forwarded-sources flag alone decides ACTIVE versus INACTIVE (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:171-199).
2. P2P mode has only ACTIVE and INTERRUPTED; without freeze detection the status is always ACTIVE (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:201-210).
3. Timeouts: restoring window 10 s, RTC-mute grace 10 s normally, 2.5 s in P2P, and 500 ms when the track is out of forwarded sources (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:55-72).
4. A second, stats-based freeze detector watches `framesDecoded` per SSRC for browsers with unreliable mute events (Chrome M144+, Firefox, Safari); a decrease means decoder restart, not stall, and an absent SSRC starts the stall timer (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:402-463).
5. Entering forwarded sources sets a timestamp; the status becomes RESTORING and escalates to INTERRUPTED after `DEFAULT_RESTORING_TIMEOUT` via a self-rescheduling check (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:620-650).
6. On transition to INACTIVE or INTERRUPTED the module also sends `remoteSourceSuspended` or `remoteSourceInterrupted` rtcstats entries, matching the bridge's own suspend vocabulary (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts:675-694).

## Rust design

No port. Client behavior reference for the `bridge` crate: the `inactive` versus `interrupted` distinction is how stock clients explain bridge adaptivity and last-N drops to users, so conformance tests assert which bridge action produces which client state. For the Nitro stats module, this per-track state machine is a candidate for a native timer wheel (docs/10 C7 semantics).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Native per-track state machine with one timer wheel instead of N `setTimeout` chains (docs/10 C6/C7) | Fewer wakeups per participant at 100+ streams; damped feedback to SFU | Must copy timeout constants exactly | docs/10-performance-playbook.md#3; each track schedules up to two timers today |

## Tests and fixtures

Upstream reference test: `TrackStreamingStatus.spec.ts` (lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.spec.ts, other agent's batch). Fixture: a bridge `ForwardedSources` JSON capture plus a getStats framesDecoded series. Not required by this record alone.

## Open questions

none
