---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/JvbLastNKtTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/JvbLastNKtTest.kt
lang: kt
loc: 35
kind: test
priority: 2
target: bridge
subsystem: control.conference
status: done
decision: port
risk: low
requirements: []
touchpoints: [last-n]
rust_crates: []
perf_items: 0
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/JvbLastNKtTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/JvbLastN.kt]]"
---
## Purpose

Table test for the top-level `calculateLastN` helper that merges endpoint, conference, and load-management Last-N values.

## In the system

Tests the free function `calculateLastN` in `JvbLastN.kt` (source record: JvbLastN.md). No mocks; pure function.

## Behavior notes

1. Any `-1` input means "unset"; two unset inputs yield -1, and one unset input yields the other value (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/JvbLastNKtTest.kt:25-31).
2. When both are set the minimum wins: `calculateLastN(2, 3) == 2`, and the three-argument form behaves the same for the extra limit (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/JvbLastNKtTest.kt:28-32).
1. Structure (citation-gate pass, grep-verified): the file declares `JvbLastNKtTest` (JvbLastNKtTest.kt:21).

## Rust design

Port as a unit test on `calculate_last_n(Option<i32>, ...) -> i32` in `crates/bridge/src/last_n.rs` (or `crates/bridge/tests/jvb_last_n_test.rs`). Keep the literal table: (-1,-1)→-1, (-1,10)→10, (10,-1)→10, (2,3)→2, and the three-arg rows.

## Performance opportunities

none applies — pure-function test.

## Tests and fixtures

Port as-is; the assertion table at lines 25-32 is the whole vector set.

## Open questions

none
