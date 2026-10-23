---
id: lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts
repo: lib-jitsi-meet
path: modules/detection/P2PDominantSpeakerDetection.ts
lang: ts
loc: 60
kind: source
priority: 2
target: client
subsystem: client.detection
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
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts]]"
---
## Purpose

In P2P mode there is no bridge to elect the dominant speaker, so this class converts local audio-level events into `DOMINANT_SPEAKER_CHANGED` events to keep speaker stats working (lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts:12-19).

## In the system

Created by `JitsiConference` when P2P becomes active. Emits on the RTC event emitter, the same channel the bridge-driven path uses.

## Behavior notes

1. Speech threshold is a single constant, `audioLevel > 0.6` (lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts:10, 45-54).
2. Events are dropped when P2P is inactive, when the level is at or under the threshold, or when the level is from the local participant whose audio track is muted (lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts:49-54).
3. The emitted event carries only the participant id; the bridge path carries more context, so consumers must tolerate both shapes (lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts:56-58).

## Rust design

No port. Client behavior reference. Confirms that in P2P the client, not the bridge, produces dominant-speaker facts; a Rust P2P test client must synthesize `DOMINANT_SPEAKER_CHANGED` the same way.

## Performance opportunities

None applies. One threshold comparison per audio-level event; audio levels arrive at the stats callback rate (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream unit test. No new fixtures required.

## Open questions

none
