---
id: lib-jitsi-meet:modules/statistics/SpeakerStats.ts
repo: lib-jitsi-meet
path: modules/statistics/SpeakerStats.ts
lang: ts
loc: 195
kind: source
priority: 2
target: client
subsystem: client.stats
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["json-message@http://jitsi.org/jitmeet"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---
## Purpose

`SpeakerStats` accumulates per-user speaker facts for the speaker-stats feature: total dominant-speaker time, current dominance, silence state, display name, and face landmarks (lib-jitsi-meet:modules/statistics/SpeakerStats.ts:16-38).

## In the system

Created and updated by `SpeakerStatsCollector`; read by the app's speaker-stats UI and serialized into `json-message` speakerstats payloads for late joiners (docs/04).

## Behavior notes

1. Dominant-speaker time accounting: entering dominance starts a clock; leaving it adds the elapsed time unless silent; a silence toggle closes and reopens the clock (lib-jitsi-meet:modules/statistics/SpeakerStats.ts:105-133).
2. `faceLandmarks` is a plain array set from analytics messages; no accumulation logic here (lib-jitsi-meet:modules/statistics/SpeakerStats.ts:171-183).
3. The local user's stats object is created by the collector with a null display name and marked local (lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts:53).

## Rust design

No port. Behavior reference. The `focus`/`bridge` need not model this; the `json-message` speakerstats serialization that carries these totals must round-trip through the `xmpp` crate.

## Performance opportunities

None applies. One timestamp bookkeeping per dominance change (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `SpeakerStats.spec.ts` (other agent's batch). No new fixtures required.

## Open questions

none
