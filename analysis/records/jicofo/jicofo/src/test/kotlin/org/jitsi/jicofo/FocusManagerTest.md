---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt
lang: kt
loc: 59
kind: test
priority: 2
target: focus
subsystem: control.focus-manager
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt]]"
---

## Purpose

Tests one failure path of `FocusManager.conferenceRequest`: a conference whose MUC `ChatRoom.join()` throws. It pins error propagation, cleanup, and metrics.

## In the system

Acceptance check for the FocusManager conference lifecycle (source record for FocusManager.kt not yet written). Uses a mockk `JicofoServices` whose client connection is registered and whose `createRoom` returns a room that throws on join (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt:34-40).

## Behavior notes

1. The join exception propagates out of `conferenceRequest` unchanged — same object identity (`thrown shouldBe joinError`) (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt:44-49).
2. The failed conference is removed from the manager: `getConferences()` is empty after the throw (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt:51-53).
3. The failure does not bump `ConferenceMetrics.conferenceCount` — the count equals its pre-call value (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/FocusManagerTest.kt:42,54-56).

## Rust design

Port as `crates/focus::focus_manager::tests` with a `MockJicofoServices` fake implementing a `create_room` method that returns a `JoinError`. In Rust, error identity becomes error equality or a downcast check to the same error variant. Fact 2 pins that cleanup runs on the error path (drop the conference registration), and fact 3 pins that the gauge increments only after a successful join.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/focus::focus_manager::tests`. Vectors worth keeping: the error message "resource-constraint" and the three post-condition asserts. No fixtures.

## Open questions

none
