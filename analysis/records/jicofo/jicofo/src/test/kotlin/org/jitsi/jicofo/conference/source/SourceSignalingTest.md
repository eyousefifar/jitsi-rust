---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt
lang: kt
loc: 164
kind: test
priority: 2
target: focus
subsystem: control.source-signaling
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"

---
## Purpose

Spec for the source-diff queue that turns conference source state into jingle source-add/source-remove messages.

## In the system

Tests [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt]] `addSources`/`removeSources`/`update` and media filtering.

## Behavior notes

1. Consecutive adds merge into one `Add` update; a remove after adds folds back into the same `Add`; add-then-remove of the same source cancels out (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt:64-127).
2. `reset(newSources)` clears pending updates and re-baselines (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt:54-62).
3. Filtering: `audio=true, video=false, stripSimulcast` drops video sources and Sim groups on both baseline and updates (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt:131-161).
4. Updates are `Add`/`Remove` entries carrying a `ConferenceSourceMap` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt:66-70, 141-153).

## Rust design

Port as a diffing queue in `crates/focus`: pending map + `drain() -> Vec<SourceUpdate>`; filtering is a config-driven mask over media types and group semantics.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the add/remove interleavings above; the merge/cancel semantics are what keeps client signaling minimal.

## Open questions

none.
