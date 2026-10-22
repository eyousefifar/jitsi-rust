---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt
lang: kt
loc: 180
kind: test
priority: 2
target: bridge
subsystem: media.bandwidth-allocation
status: done
decision: port
risk: medium
requirements: []
touchpoints: ["effective-constraints", "last-n"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt]]"
---

## Purpose

Pins `getEffectiveConstraints`: which per-source `VideoConstraints` actually apply given lastN, source ordering, default constraints, and video availability.

## In the system

Helper `testSource(endpointId, sourceName, videoType)` builds `MediaSourceDesc`s; results are compared against a `zeroEffectiveConstraints` baseline mutated per case. Feeds SingleSourceAllocation expectations.

## Behavior notes

1. lastN=0 forces zero effective constraints regardless of other settings (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt:57-60).
2. With lastN=1 and no other constraints, only the top source's constraints apply; changing `defaultConstraints` changes the effective value (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt:61-73).
3. Non-zero constraints for a video-disabled source do not leak into the effective constraints, but constraints for video-enabled top sources do (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt:82-139).
4. With lastN=3 the top-3 window decides; sources low on the list with non-zero constraints do not affect the result (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt:141-180).

## Rust design

Port as `crates/bridge/tests/effective_constraints_test.rs`. Port `testSource` builder; assert effective maxHeight/frameRate per position. The zero-baseline mutation style maps to struct-update assertions in Rust.

## Performance opportunities

none applies — pure computation test.

## Tests and fixtures

Port fully; the lastN x ordering x availability matrix is the vector set.

## Open questions

none
