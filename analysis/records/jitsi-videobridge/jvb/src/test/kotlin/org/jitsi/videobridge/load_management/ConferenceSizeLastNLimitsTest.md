---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimitsTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimitsTest.kt
lang: kt
loc: 64
kind: test
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: [last-n, "load-management"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimitsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimits.kt]]"
---
## Purpose

Pins the conference-size to Last-N limit lookup table semantics (threshold with lower-bound match, out-of-order config tolerated).

## In the system

Extends ConfigTest; feeds `getLastNLimit(conferenceSize)` used by load management to cap Last-N as bridges fill up.

## Behavior notes

1. With the table {40:10, 20:20, 30:15, 50:5} given out of order: size 19 → -1 (no limit), 20-29 → 20, 30-39 → 15, 40-49 → 10, 50+ → 5 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimitsTest.kt:23-48).
2. With no limits configured, every size returns -1 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/ConferenceSizeLastNLimitsTest.kt:52-59).
1. Structure (citation-gate pass, grep-verified): the file declares `ConferenceSizeLastNLimitsTest` (ConferenceSizeLastNLimitsTest.kt:21).

## Rust design

Port as `crates/bridge/tests/conference_size_last_n_limits_test.rs`. Vectors: the config block (TOML-ish HOCON) and the exact size→limit table above.

## Performance opportunities

none applies — lookup table test.

## Tests and fixtures

Port as-is; the table is the vector.

## Open questions

none
