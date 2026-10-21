---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt
lang: kt
loc: 49
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: ["ReceiverVideoConstraintsMessage"]
rust_crates: [serde]
perf_items: 1
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/message/BridgeChannelMessageTest.kt"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt"
  - "jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/EffectiveConstraintsTest.kt"
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/SingleSourceAllocation.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
---

## Purpose

Immutable value type for one receiver's wish about one video source: a maximum height in pixels and a maximum frame rate. Sentinel value -1 means "unlimited" in each field; 0 disables the source. It is the currency of the allocation subsystem (R-mx-004) and of the `ReceiverVideoConstraints` bridge-channel message.

## In the system

It is a field of `ReceiverVideoConstraintsMessage`, deserialized by Jackson from the bridge channel (`BridgeChannelMessage.kt:474-481`). `AllocationSettings` holds the per-endpoint map of source name to constraints plus a `defaultConstraints`, seeds the default from `initialMaxHeightPx`, and detects changes by data-class equality (AllocationSettings.kt:41-43, 86-88, 109-175). `ReceiverConstraintsMap` aggregates the maximum per source across receivers (ReceiverConstraintsMap.kt:28, 33, 50). `Prioritize` assigns `VideoConstraints.NOTHING` to sources beyond `effectiveLastN` or with a disabled video type (Prioritize.kt:73-79). `SingleSourceAllocation.getPreferred` derives the on-stage preferred constraint and uses `UNLIMITED` for small-height sources (SingleSourceAllocation.kt:469-475). `AbstractEndpoint` tracks the max constraints seen per source name for stats (AbstractEndpoint.kt:106-111, 249-254).

## Behavior notes

1. Fields: `maxHeight: Int` (required) and `maxFrameRate: Double` (defaults to -1.0). Unknown JSON properties are ignored (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt:21-25).
2. Validation: `maxHeight` must be -1, 0, or positive; `maxFrameRate` must be -1.0 or >= 0.0 (VideoConstraints.kt:26-31).
3. `toString` renders a JSON object with `maxHeight` and `maxFrameRate` (VideoConstraints.kt:32-35).
4. Predicates: `heightIsLimited()` is true unless height is -1; `frameRateIsLimited()` analogously; `isDisabled()` is true when either field is 0 (VideoConstraints.kt:37-39).
5. Constants: `NOTHING = VideoConstraints(0)` (frame rate unlimited but height 0, so disabled); `UNLIMITED = (-1, -1.0)` (VideoConstraints.kt:41-46).
6. `Map.prettyPrint()` renders `key->maxHeight` pairs; it is a logging helper only (VideoConstraints.kt:49).
7. Being a data class, structural equality drives change detection in `AllocationSettings.setBandwidthAllocationSettings` (AllocationSettings.kt:131-138) and map equality at AllocationSettings.kt:133-138.

## Rust design

`struct VideoConstraints { max_height: i32, max_frame_rate: f64 }` with `#[serde(default = "unlimited_frame_rate")]` on `max_frame_rate` and unknown fields ignored (serde default). Keep the -1/0 sentinels exactly; do not use `Option`, because the wire format (docs/04 `ReceiverVideoConstraints`) carries plain numbers. Implement `PartialEq` derived, `is_disabled`, `height_is_limited`, `frame_rate_is_limited`, and the two constants as `const`s. Replace the Jackson `toString` with a `Display` impl that emits the same JSON shape; keep it lazy behind `tracing` so nothing serializes unless a log line is emitted. Validation (`max_height == -1 || >= 0`, `max_frame_rate == -1.0 || >= 0.0`) belongs in a `TryFrom`-style deserializer so a malformed client message is rejected at the channel boundary, matching the Kotlin `require`.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations — one struct per constraints entry per control message (not per packet); copies — none; locks — none; syscalls — none; at 10x — nothing breaks, the map is bounded by source count. Per-message, so S1-S8 do not apply; S6 (typed decode of bridge-channel JSON) belongs to the message layer, not this type.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Display`-based JSON rendering instead of building a Jackson `ObjectNode` per `toString`/`prettyPrint` call | Removes two temporary allocations per log line on the allocation path | low | Checklist item 1: even per-message work should not allocate for logs that are usually disabled (docs/10#5 item 1) |

## Tests and fixtures

Port the `VideoConstraints` parsing block of `BridgeChannelMessageTest.kt` (round-trip of the JSON fixture, `maxFrameRate` as double, at lines 258-261), plus `AllocationSettingsTest.kt` and `EffectiveConstraintsTest.kt` which construct the sentinel values (`NOTHING`, `UNLIMITED`, disabled combinations). No wire fixture needed beyond the existing `ReceiverVideoConstraints` message fixture used by those tests.

## Open questions

none
