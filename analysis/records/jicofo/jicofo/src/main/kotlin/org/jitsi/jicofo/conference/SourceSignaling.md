---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt
lang: kt
loc: 103
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: medium
requirements: [R-fc-004]
touchpoints: ["Jingle (XEP-0166)"]
rust_crates: []
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt"
fixtures_needed: ["jingle/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourcesToAddOrRemove.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt]]"
---
## Purpose

Per-endpoint bookkeeping of which sources have been signaled to a client. It keeps a pre-filtered "signaled" set and a pre-filtered "updated" set, filters both by the endpoint's media support (and optionally strips simulcast), and computes the minimal `source-add`/`source-remove` delta to send.

## In the system

Each `Participant` constructs exactly one instance with its audio/video support and the `stripSimulcast` config (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:100-104). `Participant` calls `addSources`/`removeSources` on remote changes (Participant.kt:252, 309), `update()` when the queued-signaling task fires (Participant.kt:327), and `reset()` when building the initial offer (Participant.kt:265). Tested by `SourceSignalingTest` (jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt).

## Behavior notes

1. State is two `ConferenceSourceMap`s: `signaledSources` (pre-filtered, what was signaled) and `updatedSources` (pre-filtered, requested state) (jicofo:.../SourceSignaling.kt:43-49).
2. `addSources`/`removeSources` only mutate `updatedSources`; nothing is sent until `update()` (lines 51-57).
3. `update()` filters both maps, computes `us - ss` as adds and `ss - us` as removes (SourceSignaling.kt:66-67; the removals list is reported first), then resets `signaledSources` to `updatedSources` and returns the operations, removes first, adds second (lines 63-77).
4. `reset(s)` sets both maps to copies of `s` and returns `s.filter()` — the filtered set to embed in the initial offer (lines 89-93).
5. `filter()` strips sources of unsupported media types and, when `stripSimulcast` is set, strips simulcast groups (lines 95-102).
6. `debugState` exposes both maps plus the supported media types (lines 79-87).

## Rust design

Direct struct port: `SourceSignaling { signaled: ConferenceSourceMap, updated: ConferenceSourceMap, supported_media_types: MediaTypeSet, strip_simulcast: bool }`. `update()` returns `Vec<SourcesToAddOrRemove>` in the same remove-then-add order. Set difference and filter reuse the ported `ConferenceSourceMap` operators ([jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt] record). No async; the caller (the conference actor) owns synchronization, replacing the `synchronized(sourceSignaling)` blocks in `Participant`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache the filtered snapshot of `updatedSources` so `update()` does not re-filter the full map per call (upstream filters both maps on every update, lines 64-65) | Removes one full-map copy+filter per signaled change | medium | Checklist items 1-2: a source burst filters the whole conference source map per participant per event; risk is drift between cached filter and map state, mitigated by updating the cache inside the same mutation |

No packet-path or transport technique applies: pure set arithmetic per signaling event.

## Tests and fixtures

Port `SourceSignalingTest` (tests_to_port); it covers the delta computation, media-type filtering, and simulcast stripping. Fixtures: `jingle/` needs one `source-add` IQ pair (before/after a media strip) to pin the wire result of `update()` ordering (remove before add).

## Open questions

none
