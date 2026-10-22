---
id: jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt
repo: jitsi-videobridge
path: jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt
lang: kt
loc: 125
kind: test
priority: 2
target: bridge
subsystem: media.bandwidth-allocation
status: done
decision: port
risk: low
requirements: []
touchpoints: ["ReceiverVideoConstraints", "last-n"]
rust_crates: [serde_json]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt]]"
---

## Purpose

Pins `AllocationSettings` update semantics: source-name signaling, `changed` detection, and assumed-bandwidth clamping.

## In the system

Builds settings from `ReceiverVideoConstraints` JSON via `withNewConfig`-free helpers; settings feed BandwidthAllocator. Source record linked.

## Behavior notes

1. With source-name signaling, `onStageSources`/`selectedSources` are kept verbatim ("S1","S2" / "S3","S4") and the legacy `onStageEndpoints`/`selectedEndpoints` lists stay empty (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt:27-46).
2. An empty receiver constraints update and a default-constraints update both count as `changed = true` when initial constraints differ; re-applying the initial value does not (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt:53-91).
3. Explicitly set `defaultConstraints` (maxHeight 720) are sticky: a later default does not overwrite them and is not a change (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt:82-91).
4. Assumed bandwidth is clamped to the configured cap (2e7): 10_000_000 stays, 2_000_000 stays, and the default value is not a change (jitsi-videobridge:jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt:95-119).

## Rust design

Port as `crates/bridge/tests/allocation_settings_test.rs` over the ported `AllocationSettings::update`. Vectors: the S1-S4 name lists, maxHeight 720, and the 10_000_000/2_000_000 bps values.

## Performance opportunities

none applies — settings-merge semantics test.

## Tests and fixtures

Port as-is; JSON shapes for ReceiverVideoConstraints are the fixtures.

## Open questions

none
