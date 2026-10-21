---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourcesToAddOrRemove.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourcesToAddOrRemove.kt
lang: kt
loc: 40
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: low
requirements: [R-fc-004]
touchpoints: ["Jingle (XEP-0166)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
---

## Purpose

A value type pairing a `ConferenceSourceMap` with an add/remove action. It is the unit `SourceSignaling.update()` returns and `Participant.sendQueuedRemoteSources` sends to the peer.

## In the system

Produced only by `SourceSignaling.update()` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt:69-76) and consumed only by `Participant.sendQueuedRemoteSources`, which dispatches `jingleSession.addSource`/`removeSource` on the action (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:325-336).

## Behavior notes

1. `AddOrRemove` is a two-value enum, `Add` and `Remove` (jicofo:.../SourcesToAddOrRemove.kt:25-28).
2. The data class holds `action` plus `sources` (lines 31-34). It carries no filtering logic of its own.
3. `debugState` renders the action and the source map as JSON (lines 35-39).

## Rust design

Trivial port: `enum AddOrRemove { Add, Remove }` and `struct SourcesToAddOrRemove { action: AddOrRemove, sources: ConferenceSourceMap }` in the `focus` crate. Keep the debug rendering behind `tracing` or the debug-state JSON builder.

## Performance opportunities

none applies: a pure value type with no per-message work beyond moving a map reference.

## Tests and fixtures

Covered indirectly by `SourceSignalingTest` (see [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt] record); no dedicated upstream test exists. The `jingle/` fixture set pins the emitted IQs.

## Open questions

none
