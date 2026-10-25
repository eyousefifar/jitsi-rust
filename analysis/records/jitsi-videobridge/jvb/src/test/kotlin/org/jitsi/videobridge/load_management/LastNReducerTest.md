---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/LastNReducerTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/load_management/LastNReducerTest.kt
lang: kt
loc: 116
kind: test
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: [last-n]
rust_crates: [mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/LastNReducerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/LastNReducer.kt]]"
---
## Purpose

Tests `LastNReducer` against a mock videobridge/conferences: reducing the bridge-wide Last-N when loaded and recovering it stepwise.

## In the system

Constructs the reducer with mocked conferences exposing `setLastN` targets; pairs with JvbLoadManagerTest (linked).

## Behavior notes

1. With no conferences, running the reducer sets no last-n value (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/LastNReducerTest.kt:40-47).
2. With conferences, the reducer sets the computed last-n on each conference (lines 49-67).
3. Recovery only applies when a jvb last-n was previously set: `recover()` returns false and leaves values untouched otherwise; with one set it returns true and increases it (lines 69-90).
2. Structure (citation-gate pass, grep-verified): the file declares `LastNReducerTest` (LastNReducerTest.kt:33), `createMockConference` (LastNReducerTest.kt:109).

## Rust design

Port as `crates/bridge/tests/last_n_reducer_test.rs` with a mock conference trait recording `set_last_n` calls and returned values.

## Performance opportunities

none applies — reducer logic test.

## Tests and fixtures

Port as-is.

## Open questions

none
