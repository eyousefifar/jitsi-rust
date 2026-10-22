---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceConfigTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceConfigTest.kt
lang: kt
loc: 58
kind: test
priority: 2
target: focus
subsystem: control.config
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: ["config"]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt]]"
---

## Purpose

Tests `ConferenceConfig.getSourceSignalingDelayMs`, the per-conference-size source-signaling delay ladder configured through `jicofo.conference.source-signaling-delays`.

## In the system

Acceptance check for the ConferenceConfig config bean (no record yet; source is `jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt`, worklist `todo`). The lookup is a floor map: `floorEntry(conferenceSize)?.value ?: 0` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt:118).

## Behavior notes

1. With no configuration, every conference size 0..100 gets delay 0 (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceConfigTest.kt:27-31).
2. The config keys are intentionally written out of order ({200:1000, 100:500, 300:2000}); the loader must sort them into a threshold map (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceConfigTest.kt:33-42).
3. Floor semantics: sizes below the lowest threshold (0, 50, 99) get 0; 100-199 get 500; 200-299 get 1000; 300 and above (5000) get 2000 (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceConfigTest.kt:43-53).

## Rust design

Port as `crates/focus::config::conference_config::tests`. Represent the ladder as a sorted `Vec<(u32, u64)>` with a `binary_search_by` floor lookup, or a `BTreeMap` with `range(..=size).next_back()`. The out-of-order config at fact 2 pins that parsing sorts entries; keep the literal HOCON block as a config-string fixture in the test.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/focus::config::conference_config::tests`. Vectors worth keeping: the threshold table (100,500) (200,1000) (300,2000) with the boundary probes 99/100, 199/200, 299/300, 5000. No fixtures.

## Open questions

none
