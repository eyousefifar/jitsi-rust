---
id: lib-jitsi-meet:service/statistics/AnalyticsEvents.ts
repo: lib-jitsi-meet
path: service/statistics/AnalyticsEvents.ts
lang: ts
loc: 610
kind: source
priority: 2
target: client
subsystem: client.statistics
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/statistics/AnalyticsEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/AnalyticsAdapter.ts]]"
---
## Purpose

The analytics event vocabulary: type/action constants plus factory functions that build analytics event objects for every client-side operational event.

## In the system

Consumed by `JitsiMeetJS.ts`, `JitsiConferenceEventManager.ts`, `JitsiConnection.ts`, `JitsiConference.ts`, and the analytics adapters. Pure data plus pure factory functions.

## Behavior notes

1. The constants pin the analytics taxonomy: types (`operational`, `page`, `track`, `ui`), jingle actions (`ice-restart.requested`, `session-accept.timeout`, `quality.fallback`), and event names (`ice.duration`, `remote.video.decoding`, `track.no-bytes-sent`) (lib-jitsi-meet:service/statistics/AnalyticsEvents.ts:30-246).
2. Factory functions like `createRtpStatsEvent`, `createTransportStatsEvent`, `createTrackStreamingStatusEvent`, and `createAudioWedgeRecoveryEvent` assemble named-field event objects consumed by `modules/statistics/AnalyticsAdapter.ts` (lib-jitsi-meet:service/statistics/AnalyticsEvents.ts; count from the spec's export list).
3. The events are client telemetry only; they reach the analytics backend through the adapter, never through the Jitsi wire protocols (docs/04 has no analytics namespace).
2. Structure (citation-gate pass, grep-verified): see `createBridgeDownEvent` (AnalyticsEvents.ts:253), `createConnectionFailedEvent` (AnalyticsEvents.ts:267).

## Rust design

Behavior reference. If the Nitro stats module forwards analytics natively (docs/05, C5), keep the event names and field names byte-stable so backend dashboards do not fork by client build.

## Performance opportunities

None applies. Event construction at human-rate (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream spec pins the constants and factory existence. No fixtures.

## Open questions

none.
