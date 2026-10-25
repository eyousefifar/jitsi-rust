---
id: lib-jitsi-meet:JitsiMeetJS.ts
repo: lib-jitsi-meet
path: JitsiMeetJS.ts
lang: ts
loc: 665
kind: source
priority: 2
target: client
subsystem: client.core
status: done
decision: adapt
risk: medium
requirements: [R-cl-002, R-cl-003]
touchpoints: ["conference@jitsi.org/protocol/focus", "colibri websocket JSON"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:index.js]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/PreCallTest.ts]]"
  - "[[lib-jitsi-meet:modules/settings/Settings.ts]]"
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
  - "[[lib-jitsi-meet:JitsiMediaDevices.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/NetworkInfo.ts]]"
  - "[[lib-jitsi-meet:modules/detection/TrackVADEmitter.ts]]"
  - "[[lib-jitsi-meet:modules/webaudio/AudioMixer.ts]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionService.js]]"
  - "[[lib-jitsi-meet:modules/util/Deferred.ts]]"
---
## Purpose

`JitsiMeetJS` is the public API object of the library. It aggregates the classes, error and event enums, constants, and the init/GUM/join entry points that every stock client calls first (lib-jitsi-meet:JitsiMeetJS.ts:130-133).

## In the system

Module-level state: the singleton `mediaDevices` (lib-jitsi-meet:JitsiMeetJS.ts:128), the `hasGUMExecuted` flag, and the default log level set at import time (lib-jitsi-meet:JitsiMeetJS.ts:48-54). `index.js` merges it with any pre-existing `window.JitsiMeetJS` namespace on script-tag load.

## Behavior notes

1. `init(options)` wires the whole library: optional RTCStats log collector, `mediaDevices.init()`, `Settings.init(externalStorage)`, `Statistics.init(options)`, `window.connectionTimes`, analytics disposal unless `enableAnalyticsLogging`, then `RTC.init(options)` (lib-jitsi-meet:JitsiMeetJS.ts:369-401).
2. `createLocalTracks` records GUM timing in `window.connectionTimes` including a first-GUM pair, sends success/error analytics with requested devices and resolution, starts local audio-level stats when enabled, and resolves real device IDs from the device list (lib-jitsi-meet:JitsiMeetJS.ts:193-284).
3. `joinConference(roomName, appId, token, options)` is the one-call path: for JaaS app IDs starting with `vpaas-magic-cookie` it merges a full default config (8x8 domains, `wss` service URL, conference-request URL, rtcstats endpoint) (lib-jitsi-meet:JitsiMeetJS.ts:461-489). On `CONNECTION_ESTABLISHED` it resolves the promise, then in a `queueMicrotask` adds the given tracks, joins, and sends default receiver constraints of `maxHeight: 720` with `lastN: -1` (lib-jitsi-meet:JitsiMeetJS.ts:500-522).
4. The default receiver constraints in fact 3 are wire behavior the bridge sees: every `joinConference` client asks for 720p on all streams unless the app overrides (lib-jitsi-meet:JitsiMeetJS.ts:516-520). Bridge-side receiver-constraint handling must expect this shape.
5. `createLocalTracksFromMediaStreams` throws `track.no_stream_tracks_found` when the stream lacks the requested kind and `track.too_many_tracks_in_stream` when it has more than one (lib-jitsi-meet:JitsiMeetJS.ts:292-311).
6. The export object fixes the public vocabulary: `errors` (audioTranslation, conference, connection, track), `events` (conference, connection, connectionQuality, detection, e2eping, mediaDevices, rtcstats, track), `constants` (iceRestartReason, recording, sipVideoGW, trackStreamingStatus, transcriptionStatus), plus logging controls and `version: COMMIT_HASH` (lib-jitsi-meet:JitsiMeetJS.ts:161-167, 334-352, 662).

## Rust design

No port. Client behavior reference with two Nitro-relevant notes (docs/05):

1. `joinConference`'s queueMicrotask ordering (resolve promise, then add tracks, then join, then constraints) defines the sequence a Rust-accelerated client must preserve, or track-add-before-join semantics drift.
2. The JaaS default-config blob is a template of what a self-hosted client must supply explicitly; the `xmpp` crate test client should carry an equivalent config struct.

## Performance opportunities

None applies. This is per-session setup and one-shot GUM orchestration, not a per-message or per-packet path (docs/10-performance-playbook.md#5 items 1-6). The GUM path itself is benchmarked under the RTC module record.

## Tests and fixtures

Upstream reference test: `JitsiMeetJS.spec.ts` (lib-jitsi-meet:JitsiMeetJS.spec.ts, other agent's batch). For the corpus: capture one real `joinConference` flow against a stock deployment as a fixture for the receiver-constraints default. No new fixture set required by this file alone.

## Open questions

1. `setNetworkInfo` forwards to `NetworkInfo.updateNetworkInfo` (lib-jitsi-meet:JitsiMeetJS.ts:650-652); confirm whether React Native is the only caller. Resolve by grepping the jitsi-meet app tree. resolved: not RN-only: the react web app also dispatches setNetworkInfo via its net-info middleware (jitsi-meet:react/features/base/net-info/middleware.ts:5,40)
