---
id: lib-jitsi-meet:modules/settings/Settings.ts
repo: lib-jitsi-meet
path: modules/settings/Settings.ts
lang: ts
loc: 124
kind: source
priority: 2
target: client
subsystem: client.core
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
  - "[[lib-jitsi-meet:modules/util/UsernameGenerator.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
---
## Purpose

`Settings` is the persistent settings singleton: `machineId` (device identity), `callStatsUserName` (stats identity), and `sessionId`, stored in localStorage or an injected external storage (lib-jitsi-meet:modules/settings/Settings.ts:19-38).

## In the system

Initialized by `JitsiMeetJS.init` with optional external storage for React Native (lib-jitsi-meet:JitsiMeetJS.ts:386). `machineId` rides conference and stats signaling as `machine-uid`; `callStatsUserName` is the rtcstats `localId` (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:152).

## Behavior notes

1. `callStatsUserName` is generated once with `_generateStatsId` and persisted under key `callStatsUserName` (lib-jitsi-meet:modules/settings/Settings.ts:27-40).
2. `machineId` migrates a legacy `billingId` value into `jitsiMeetId`, else generates a new id via the uuid generator; the legacy key check happens on every read (lib-jitsi-meet:modules/settings/Settings.ts:49-70).
3. `init` swaps the storage backend at runtime, which is how React Native injects its own storage (lib-jitsi-meet:modules/settings/Settings.ts:42-47).

## Rust design

No port. Behavior reference for the Nitro client and for server-side analytics joins: `machine-uid` presence attributes and rtcstats `localId` values derive from these persisted ids, so a Rust test client should persist identities the same way to produce realistic traces.

## Performance opportunities

None applies. Lazy one-time generation with cached values (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

none
