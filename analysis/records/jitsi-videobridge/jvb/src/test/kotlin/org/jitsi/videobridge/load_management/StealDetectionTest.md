---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/StealDetectionTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/load_management/StealDetectionTest.kt
lang: kt
loc: 56
kind: test
priority: 2
target: bridge
subsystem: control.load-management
status: done
decision: port
risk: low
requirements: []
touchpoints: ["cpu-steal", "load-management"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/StealDetectionTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/load_management/StealDetection.kt]]"
---
## Purpose

CPU steal detection from `/proc/stat`-format files: steal percentage math and robustness against malformed input.

## In the system

Writes synthetic `/proc/stat` lines into a temp file the detector reads via an injectable path. The first read has no delta baseline.

## Behavior notes

1. The first update returns load 0.0 (no baseline delta) (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/StealDetectionTest.kt:27-29).
2. With deltas steal=100/total=900 the load is 100/900 within 1e-6 (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/load_management/StealDetectionTest.kt:30-35).
3. Malformed lines ("cpu abcd ..."), missing "cpu" prefix, empty file, missing steal field, and zero total delta all yield 0.0 instead of throwing (lines 36-53).
1. Structure (citation-gate pass, grep-verified): the file declares `StealDetectionTest` (StealDetectionTest.kt:8).

## Rust design

Port as `crates/bridge/tests/steal_detection_test.rs` reading from an injectable path (tempfile). Keep the exact /proc/stat line literals as vectors.

## Performance opportunities

none applies — parser robustness test.

## Tests and fixtures

Port as-is; the cpu-line literals are the vectors.

## Open questions

none
