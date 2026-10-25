---
id: lib-jitsi-meet:modules/RTCStats/RTCStats.ts
repo: lib-jitsi-meet
path: modules/RTCStats/RTCStats.ts
lang: ts
loc: 331
kind: source
priority: 2
target: client
subsystem: client.stats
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
  - "[[lib-jitsi-meet:modules/RTCStats/DefaulLogStorage.ts]]"
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStatsEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
---
## Purpose

`RTCStats` is the singleton that bridges the library to the rtcstats server. It proxies WebRTC globals through `@jitsi/rtcstats`, connects a trace websocket, sends identity and stats entries, and hosts the default log collector (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:31-37).

## In the system

`JitsiConnection.connect` calls `startWithConnection` (lib-jitsi-meet:JitsiConnection.ts:110); `JitsiConference` calls `attachToConference` on creation; `JitsiMeetJS.init` and `joinConference` attach the default log collector (lib-jitsi-meet:JitsiMeetJS.ts:379, 463).

## Behavior notes

1. Initialization is once-per-app: repeated `rtcstatsInit` would rewrite the WebRTC globals multiple times, so `_initialized` guards it (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:75-87). React Native does not reload the JS context between conferences, hence the singleton and its per-conference re-attach (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:119-127).
2. Stats entries sent while the trace websocket is down are buffered up to `MAX_PENDING_STATS_ENTRIES = 100` and replayed in order on connect; the cap keeps the earliest entries, which carry the root cause (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:18-29, 302-315, 256-267).
3. `attachToConference` sends identity once on `CONFERENCE_JOINED` with `localId` from `Settings.callStatsUserName`, endpoint id, breakout flag, meeting unique id, and the commit hash; it re-connects the trace only when the connection did not already start it (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:144-205).
4. `reset()` flushes logs then closes the trace on `CONFERENCE_LEFT`; a null trace makes `sendStatsEntry` buffer-only (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:287-293).
5. The log collector wraps `DefaultLogStorage` with a 10000-byte default entry cap (lib-jitsi-meet:modules/RTCStats/RTCStats.ts:320-328).

## Rust design

No port. Client behavior reference. The Nitro `stats` module (docs/05 C5) replaces this on native: a ring buffer of typed stats with one `snapshot()` call. The buffer-while-disconnected pattern with an explicit cap and ordered replay is the semantics to copy; note the doc-09 3.1 failure-counter guidance for the native variant.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| C5: native stats ring buffer instead of per-entry JS objects and websocket writes | Kills per-packet JS stat loops; one typed struct per snapshot | Keep units identical to bridge stats | docs/10-performance-playbook.md#3; stats are read per getStats poll (10 s default here, RTCStats.ts:66) but the entry objects are per event |

## Tests and fixtures

No dedicated upstream unit test. Port the pending-entry cap and replay order as a Rust unit test for the Nitro stats module. Fixture: one rtcstats websocket session capture is optional; not required.

## Open questions

1. Whether `rtcstatsPollInterval` default 10000 ms matches the `pcStatsInterval` used elsewhere. Resolve by grepping statistics.ts for `pcStatsInterval`. resolved: they match: Statistics.pcStatsInterval defaults to 10000 (lib-jitsi-meet:modules/statistics/statistics.ts:76) and rtcstatsPollInterval defaults to 10000 as the record states
