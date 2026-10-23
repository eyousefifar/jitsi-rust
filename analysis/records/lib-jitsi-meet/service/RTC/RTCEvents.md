---
id: lib-jitsi-meet:service/RTC/RTCEvents.ts
repo: lib-jitsi-meet
path: service/RTC/RTCEvents.ts
lang: ts
loc: 147
kind: source
priority: 2
target: client
subsystem: client.events
status: done
decision: adapt
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["service/RTC/RTCEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.ts]]"
---
## Purpose

String enum of the internal RTC-layer event names, the vocabulary of the client's RTC event bus.

## In the system

Consumed by `JitsiConferenceEventManager.ts`, `JitsiConference.ts`, `modules/connectivity/TrackStreamingStatus.ts`, `modules/RTC/RemoteAudioWedgeDetector.ts`, and the RTC module itself. Pure data.

## Behavior notes

1. About 30 event names prefixed `rtc.`, for example `DATA_CHANNEL_OPEN = 'rtc.data_channel_open'`, `DOMINANT_SPEAKER_CHANGED = 'rtc.dominant_speaker_changed'`, `FORWARDED_SOURCES_CHANGED = 'rtc.forwarded_sources_changed'` (lib-jitsi-meet:service/RTC/RTCEvents.ts:1-147).
2. `INBOUND_AUDIO_STATS` carries `{ tpc, Map<ssrc, packetsReceived> }` per stats poll and feeds the audio wedge detector (lib-jitsi-meet:service/RTC/RTCEvents.ts:68-70).
3. `AUDIO_SSRCS_REMAPPED`/`VIDEO_SSRCS_REMAPPED` signal SSRC rewriting events to consumers (lib-jitsi-meet:service/RTC/RTCEvents.ts:7-11).
4. The names are client-internal; they never cross the wire (docs/04 has no `rtc.` namespace).

## Rust design

Behavior reference. The event vocabulary is the contract the Nitro stats/RTC native modules must emit to the JS layer (docs/05, C5), so keep the strings stable in any Rust client core.

## Performance opportunities

None applies. Constant data (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream spec pins the main members. No fixtures.

## Open questions

none.
