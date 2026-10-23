---
id: lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.spec.ts
repo: lib-jitsi-meet
path: modules/RTC/RemoteAudioWedgeDetector.spec.ts
lang: ts
loc: 428
kind: test
priority: 2
target: client
subsystem: client.rtc
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/RTC/RemoteAudioWedgeDetector.spec.ts"]
fixtures_needed: ["audio-wedge/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.ts]]"
  - "[[lib-jitsi-meet:service/RTC/RTCEvents.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts]]"
---
## Purpose

Tests the remote audio wedge detector: a per-SSRC packet-count watch that fires when an unmuted remote audio stream stops receiving packets.

## In the system

Karma unit test with a mocked peerconnection emitting `RTCEvents.INBOUND_AUDIO_STATS` maps of `ssrc -> packetsReceived`, plus a 1 s tick and a 3 s wedge timeout (lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.spec.ts:38-45).

## Behavior notes

1. A non-muted audio source whose packet count stops growing for the timeout fires the wedge callback with the source name; muted sources and progressing counts do not (lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.spec.ts:46-327).
2. Resuming media transfer restarts the detection window, and SSRCs that vanish from the stats map get their bookkeeping cleared (lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.spec.ts:329-381).
3. The detector evaluates only stats events for its own peerconnection and stops after `stop()` (lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.spec.ts:383-425).

## Rust design

Port as a small map `ssrc -> { last_count, first_stall_at }` with a monotonic clock, evaluated per inbound-audio stats poll. Keep it O(ssrcs).

## Performance opportunities

None applies. One pass over a small map per stats poll (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the threshold, window-restart, and stats-wiring cases to the client Rust core audio module. Fixture `analysis/fixtures/audio-wedge/` holds a packet-count time series.

## Open questions

none.
