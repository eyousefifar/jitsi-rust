---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocationTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocationTest.kt
lang: kt
loc: 420
kind: test
priority: 2
target: bridge
subsystem: media.bandwidth-allocation
status: done
decision: port
risk: high
requirements: []
touchpoints: ["svc-layers", "simulcast", "bwe"]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocationTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
---
## Purpose

Per-source allocation conformance: which layer of one source is selected at a given bandwidth, with simulcast and SVC encodings.

## In the system

Builds `MediaSourceDesc`s with encoding lists directly and asserts the selected `SingleSourceAllocation` outcome; the finest-grained allocator test after BitrateControllerTest.

## Behavior notes

1. Bandwidth steps move the selection up the encoding ladder; insufficient bandwidth keeps or drops the current layer rather than jumping (behavior pinned by the expectation tables in the "allocation" contexts).
2. Simulcast sources select among independent encodings by bitrate; SVC sources walk dependency layers so a selected layer implies all lower ones (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocationTest.kt:25-90 fixture builders, expectations throughout).
3. Improvement/degradation steps follow the ordered encoding list; the test pins monotonic behavior across repeated calls (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocationTest.kt:100-420).
1. Structure (citation-gate pass, grep-verified): the file declares `SingleSourceAllocationTest` (SingleSourceAllocationTest.kt:34).

## Rust design

Port as `crates/bridge/tests/single_source_allocation_test.rs`. Port the encoding-descriptor builders; drive `improve`/`degrade` steps and assert selected layer indices. Golden tables copied per context.

## Performance opportunities

none applies — ladder-selection correctness test.

## Tests and fixtures

Port fully; the encoding descriptors (SSRC lists, layer bitrates) are the vectors.

## Open questions

none
