---
id: jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMap.kt
repo: jitsi-videobridge
path: jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMap.kt
lang: kt
loc: 84
kind: source
priority: 0
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: ["jvb/src/test/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMapTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/VideoConstraints.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt]]"
---

## Purpose

`ReceiverConstraintsMap` aggregates, for one sending source, the `VideoConstraints` of every receiver that wants it. It maintains the maximum `maxHeight` over the live entries so the sender-side constraint signal is a single number.

## In the system

This is the sender side of receiver constraints. `AbstractEndpoint` keeps one map per source name in `receiverVideoConstraints` and calls `put`/`remove` from `addReceiver`, `removeReceiver`, and `removeSourceReceiver`, signaling changes with the map's `maxHeight` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/AbstractEndpoint.kt:67-69, 349-393). Receivers register through the `effectiveVideoConstraintsChanged` event from their own `BandwidthAllocator` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:659-672). The result drives `SenderSourceConstraintsMessage` toward the sending client. This mirrors the receive-side `AllocationSettings` (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/AllocationSettings.kt:61).

## Behavior notes

1. All operations synchronize on a single lock; `maxHeight` starts at 0 (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/cc/allocation/ReceiverConstraintsMap.kt:27-31).
2. `put` returns the old value and updates `maxHeight`: -1 (unlimited) wins outright; a value >= the current max raises it; when the replaced entry held the max, the map rescans (ReceiverConstraintsMap.kt:33-48).
3. `remove` rescans only when the removed entry held the max (ReceiverConstraintsMap.kt:50-58).
4. `findNextMax` walks the values: an entry equal to the old max returns it immediately; otherwise it tracks the highest seen, treating -1 as the top (ReceiverConstraintsMap.kt:66-76).
5. Debug state serializes the map and the max (ReceiverConstraintsMap.kt:78-81).

## Rust design

`struct ReceiverConstraintsMap { map: HashMap<EndpointId, VideoConstraints>, max_height: i32 }` owned by the sending endpoint's task; the lock and `synchronized` callers disappear under R-mx-006 single-task ownership. Port facts 2 to 4 exactly, including the -1 semantics. `put` returns the displaced value so the caller can decide whether to signal.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): touched once per receiver-constraints change per source, never per packet. Worst case one O(n) rescan per removal of the max holder (fact 3).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep a sorted multiset (or count map) of heights for O(log n) max maintenance instead of rescans | Removes O(n) scans when the top receiver leaves | low | Checklist item 5: at 10x scale the top receiver churns on every stage-view switch; a count map makes put/remove symmetric |

## Tests and fixtures

Port `ReceiverConstraintsMapTest` (84 loc): it pins the max-tracking sequence including removals (lines 28-45). Pure logic; no fixture needed.

## Open questions

none
