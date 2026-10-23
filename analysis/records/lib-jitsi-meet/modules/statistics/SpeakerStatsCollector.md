---
id: lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts
repo: lib-jitsi-meet
path: modules/statistics/SpeakerStatsCollector.ts
lang: ts
loc: 215
kind: source
priority: 2
target: client
subsystem: client.stats
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["json-message@http://jitsi.org/jitmeet", "jitsi-participant-metadata presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStats.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts]]"
---
## Purpose

`SpeakerStatsCollector` maintains the map of `SpeakerStats` for a conference from join/leave/dominant-speaker events (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts:31-36).

## In the system

Created by `JitsiConference`; listens to `USER_JOINED`, `USER_LEFT`, `DISPLAY_NAME_CHANGED`, and `DOMINANT_SPEAKER_CHANGED`.

## Behavior notes

1. The local user's entry is created immediately at collection start (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts:53).
2. Dominant-speaker events update both the previous and the new dominant user's models, passing the `silence` flag through so silent dominance does not accrue time (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts:57-100).
3. In P2P mode the events come from `P2PDominantSpeakerDetection` instead of the bridge, so the collector is source-agnostic (lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts:56-58).

## Rust design

No port. Client behavior reference. The speakerstats `json-message` payload that late joiners receive must reflect these totals; the `xmpp` crate models the payload.

## Performance opportunities

None applies. Event-rate updates (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `SpeakerStatsCollector.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
