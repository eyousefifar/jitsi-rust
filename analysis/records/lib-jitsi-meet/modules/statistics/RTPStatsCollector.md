---
id: lib-jitsi-meet:modules/statistics/RTPStatsCollector.js
repo: lib-jitsi-meet
path: modules/statistics/RTPStatsCollector.js
lang: js
loc: 800
kind: source
priority: 2
target: client
subsystem: client.stats
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["colibri websocket JSON"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
---
## Purpose

`StatsCollector` polls `RTCPeerConnection.getStats` per interval and emits the whole conference stats object as `CONNECTION_STATS`, plus narrower events: inbound video, byte-sent, encode-time, and audio levels (lib-jitsi-meet:modules/statistics/RTPStatsCollector.js:157-166, 454-472, 786-795).

## In the system

Started by `Statistics` per peer connection. Consumers: `ConnectionQuality`, `QualityController`, `TrackStreamingStatusImpl` (framesDecoded), and analytics.

## Behavior notes

1. Two poll intervals: audio levels use `audioLevelsInterval`, full stats use `statsInterval`; the local audio level uses a 2.5x scaling factor so values match what `getStats` reports (lib-jitsi-meet:modules/statistics/RTPStatsCollector.js:166-175, 233-247).
2. `SsrcStats` and `ConferenceStats` accumulate per-SSRC and per-connection values between polls (lib-jitsi-meet:modules/statistics/RTPStatsCollector.js:31-155).
3. The poll result also feeds `RemoteAudioWedgeDetector` from the same `getStats` batch, avoiding a second polling loop (lib-jitsi-meet:modules/statistics/RTPStatsCollector.js:552-556).
4. Stop clears timers and the callback state; start accepts whether audio-level collection is on (lib-jitsi-meet:modules/statistics/RTPStatsCollector.js:209-233).

## Rust design

No port. Behavior reference. The `CONNECTION_STATS` object shape (per-SSRC bitrate, packet loss, resolution, framerate, framesDecoded) is the schema the bridge sees indirectly and the Nitro stats module must reproduce (docs/10 C5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| C5: native getStats polling with typed deltas; JS receives one struct per interval | Removes per-poll object churn over 100s of stats dictionaries | Must keep field names for analytics parity | docs/10-performance-playbook.md#3; the JS path walks every stats entry per poll |

## Tests and fixtures

Upstream reference test: none dedicated. Fixture: one `getStats` JSON dump from a live call, as protocol test data for the Nitro stats module. Not required by this record alone.

## Open questions

none
