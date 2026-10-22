---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TimeExpiringCache.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TimeExpiringCache.kt
lang: kt
loc: 105
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt]]"
---

## Purpose

A generic cache keyed by an ordered index type. It stores each value with its insertion time and prunes on insert: by a data timeout and a maximum element count, with best-effort accuracy (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TimeExpiringCache.kt:23-46).

## In the system

Dead code. A grep of the whole clone (all modules, main and test trees) finds no user except its own unit test (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt:28-35). No pipeline node constructs one.

## Behavior notes

1. Storage is a `TreeMap<IndexType, Container>` where `Container` holds the value and `timeAdded` in millis (TimeExpiringCache.kt:47, 104).
2. `insert` stores the container and prunes under the map's monitor (TimeExpiringCache.kt:49-55).
3. `get` is a plain lookup; entries are not expired on read (TimeExpiringCache.kt:57-62).
4. `forEachDescending` walks the map in descending key order and stops at the first `false` from the predicate (TimeExpiringCache.kt:64-79).
5. `clean` removes, in ascending key order, first any entries beyond `maxNumElements`, then entries with `timeAdded <= now - dataTimeout`, stopping at the first surviving entry (TimeExpiringCache.kt:81-97).
6. Pruning is documented as imperfect: ordering follows the index type, not insertion time, so older values can survive when index order diverges from insertion order (TimeExpiringCache.kt:28-35).

## Rust design

Reason for `drop`: the class has no caller in the upstream main tree (see In the system). Porting dead code adds surface without parity value. If a future module needs time-bounded history, [[jitsi-videobridge:.../util/TreeCache.kt]] already provides the AV1-history variant that is actually used, and a small `BTreeMap` with the fact 5 prune rule reproduces this class in a few lines.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): not on any path; dropped. (6) none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | dead code; no path to optimize (docs/10#5 item 6) |

## Tests and fixtures

Written reason for the empty list: the file is dropped, so its test is not ported. `TimeExpiringCacheTest.kt` exists upstream and would be the acceptance test if the class is ever revived.

## Open questions

- Whether some out-of-tree consumer (for example older `libjitsi` code) depends on this class. Resolve only if the port needs it; the clone has none. unverified beyond this clone.
