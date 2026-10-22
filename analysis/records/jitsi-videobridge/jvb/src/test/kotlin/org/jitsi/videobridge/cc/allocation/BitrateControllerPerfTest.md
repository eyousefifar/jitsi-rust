---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt
lang: kt
loc: 176
kind: test
priority: 2
target: bridge
subsystem: media.bandwidth-allocation
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["allocation-changed", "bwe"]
rust_crates: [criterion]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.md]]"
---

## Purpose

Benchmark-style scenario test: dominant-speaker switches under a bandwidth estimate, asserting the allocation sequence matches a golden expectation (not timing).

## In the system

Stub `BandwidthAllocation.Listener` at lines 72-78; `run(testName, selectedEndpoints, maxFrameHeight)` replays events; `selectNewDominantSpeaker` rotates speakers. Matchers `shouldMatch`/`shouldMatchInOrder` compare layer height/frameRate and bwe.

## Behavior notes

1. Golden comparison matches `BandwidthAllocation`s by size and per-endpoint target layer height/frameRate (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt:155-164).
2. Events must match in order, each carrying the same bandwidth estimate (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt:167-171).
3. The scenario driver rotates the dominant speaker through selected endpoints at a fixed `maxFrameHeight` (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerPerfTest.kt:115-153).

## Rust design

Port as `crates/bridge/tests/bitrate_controller_allocation_sequence_test.rs` (behavioral part) plus an optional criterion bench. Keep the golden allocation tables as fixture data.

## Performance opportunities

none applies as written — despite the name it asserts behavior, not timing; timing gates are docs/10 section 6.

## Tests and fixtures

Port the scenario + golden tables. Vectors: selected endpoint lists and maxFrameHeight per run.

## Open questions

none
