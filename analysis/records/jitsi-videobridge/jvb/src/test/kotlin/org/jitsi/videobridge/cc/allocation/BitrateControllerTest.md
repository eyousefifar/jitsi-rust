---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt
lang: kt
loc: 1722
kind: test
priority: 2
target: bridge
subsystem: media.bandwidth-allocation
status: done
decision: port
risk: high
requirements: []
touchpoints: ["last-n", "stage-view", "selected-sources", "bwe"]
rust_crates: [mockall]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.md]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.md]]"
---

## Purpose

The definitive bandwidth-allocation conformance suite: stage/tile view behavior under LastN, selection, prioritization, expiry, and bandwidth fit, with golden per-endpoint layer expectations.

## In the system

Builds `TestEndpoint`s (`createEndpoints`, `setEndpointOrdering`) with source descriptors and constraints, then runs allocations and compares `BandwidthAllocation` outcomes. The core quality gate for the Rust `crates/bridge` allocator port.

## Behavior notes

1. Expire: removing an endpoint's constraints frees its allocation; expiring during a rescheduled update is safe (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt:88-127).
2. Prioritization without selection orders by speaker recency; selecting one or multiple endpoints pins them to the front (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt:129-145).
3. Stage view: the dominant speaker on stage gets its constraints; LastN=0 forwards nothing; LastN=1 forwards only the ordered head; the on-stage screenshare that does not fit available bandwidth falls back (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt:148-260).
4. Tile view (default and 360p) and the "selected sources override dominant speaker" cases pin the videoConstraints→layer mapping, including the new source-name signaling (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/BitrateControllerTest.kt:262-330).

## Rust design

Port as `crates/bridge/tests/bitrate_controller_test.rs`, split into stage_view, tile_view, prioritize, expire modules to keep compile times sane. Port `TestEndpoint`/`createEndpoints` fixtures; golden tables stay in-file next to their context.

## Performance opportunities

none applies — behavioral conformance; allocation cost is measured by the perf gate separately.

## Tests and fixtures

Port fully; this is the largest test in the batch and the allocator's acceptance criterion. Vectors: endpoint ordering lists, constraints JSON, and expected target layers per context.

## Open questions

none
