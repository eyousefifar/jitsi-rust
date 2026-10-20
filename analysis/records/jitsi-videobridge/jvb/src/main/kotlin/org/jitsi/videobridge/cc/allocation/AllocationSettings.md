---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt
lang: kt
loc: 184
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: ["ReceiverVideoConstraintsMessage"]
rust_crates: [serde, tracing]
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BandwidthAllocator.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMap.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/config/BitrateControllerConfig.kt]]"
---

## Purpose

`AllocationSettings` is the immutable snapshot of all receiver-controlled allocation inputs: on-stage and selected sources, per-source `VideoConstraints`, `lastN`, default constraints, and an optional assumed bandwidth. `AllocationSettingsWrapper` applies `ReceiverVideoConstraintsMessage` fields one by one and reports whether the snapshot changed.

## In the system

`AllocationSettingsWrapper` is owned by `BitrateController` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/BitrateController.kt:103). `Endpoint.setBandwidthAllocationSettings` forwards the colibri-channel message into it (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:896-898). On change, `BitrateController` pushes the new snapshot into `BandwidthAllocator.update` (BitrateController.kt:174-178). `getEffectiveConstraints` reads `lastN` and the constraints map (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/Prioritize.kt:63-85). The wire message shape is `ReceiverVideoConstraintsMessage` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/message/BridgeChannelMessage.kt:474-481), docs/04 section 6.

## Behavior notes

1. Deprecated fields `onStageEndpoints`/`selectedEndpoints` exist only for old API compatibility; current defaults are empty (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt:35-38).
2. `lastN` defaults to config `videobridge.cc.initial-last-n` (AllocationSettings.kt:42, 63-67). `assumedBandwidthBps` uses -1 as the "unset" sentinel; negative values are ignored downstream (AllocationSettings.kt:44-45; BandwidthAllocator.kt:255-260).
3. `getConstraints(endpointId)` falls back to `defaultConstraints` (AllocationSettings.kt:61).
4. The wrapper seeds `defaultConstraints` from `initialMaxHeightPx`; the "default default" constraints used before the receiver ever signals any use `defaultMaxHeightPx` (AllocationSettings.kt:88, 130-134, 181-183).
5. Each message field is applied only when present, and `changed` is set only on an actual value difference (AllocationSettings.kt:109-146).
6. `defaultConstraints` handling: if the receiver never set any constraints (`everSet == false`), an absent `defaultConstraints` in the message applies `defaultDefaultConstraints`; after the first message, absent means "keep current" (AllocationSettings.kt:130-140, 165).
7. `assumedBandwidthBps` is clamped to config `assumedBandwidthLimit`; when no limit is configured the value is refused and logged (AllocationSettings.kt:147-160; BitrateControllerConfig.kt:112-115).
8. The wrapper rebuilds the immutable snapshot only when something changed (AllocationSettings.kt:162-166). `setLastN` is the dedicated path used for `initial-last-n` (AllocationSettings.kt:172-179; Endpoint.kt:1177).

## Rust design

Two types. `AllocationSettings` is a plain `Clone` struct with `Vec<String>`, `HashMap<String, VideoConstraints>`, `i32`, and `Option<i64>` for assumed bandwidth (drop the -1 sentinel). `AllocationSettingsWrapper` becomes `AllocationSettingsState` holding the mutable fields plus `ever_set: bool`. Apply logic is a pure function `apply(&mut self, &ReceiverConstraintsMessage) -> bool` ported fact by fact from facts 5 to 7. Deserialize the message with `serde` types kept as the schema source (docs/10 S6 discipline, though this path is per-control-message, not per-packet). No async, no I/O.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this code runs once per control message, never per packet. Allocations: one snapshot rebuild per changed message. No locks beyond the endpoint task. No syscalls. At 10x scale nothing breaks; the lists stay small.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store the snapshot as `Arc<AllocationSettings>` so `BandwidthAllocator` and debug output share it without deep copy | Removes a list+map clone per update per endpoint | low | Checklist item 1: the snapshot is read-only once published; cloning per update is waste on the control path |

## Tests and fixtures

Port `jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettingsTest.kt`. It covers source-name passthrough (lines 25-51), the `defaultDefaultConstraints`/`everSet` rules (lines 53-92), and the assumed-bandwidth limit clamp (lines 95+). Pure logic; no fixture needed.

## Open questions

none
