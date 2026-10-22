---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt
lang: kt
loc: 159
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
---

## Purpose

Acceptance test for `ArrayCache`: ring-buffer keyed by sequence index, insert/get/replace rules, descending iteration, hit/miss/insert statistics, and flush.

## In the system

Tests `ArrayCache<Dummy>(capacity 10, …, FakeClock)` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]). The test subclass exposes protected `updateTimeAdded` and counts `discardItem` calls.

## Behavior notes

1. Insert at the newest and older indices succeeds; an index too old (77 with window at 100) is rejected (`insertItem` false) without evicting existing entries (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt:54-74).
2. Replacing the item at the latest and at an older index succeeds; inserting indices 150..200 evicts the original window (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt:76-104).
3. `forEachDescending` walks the newest 6 entries (200 down to 195) without touching hit/miss counters (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt:106-116).
4. Miss paths (old index, newer index) and the exact counters (numInserts 52, numOldInserts 1, numHits 8, numMisses 2 accumulated by the script) are pinned; `flush` discards all and `timeAdded` records insertion time per index (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/ArrayCacheTest.kt:117-157).

## Rust design

Port as `crates/bridge::util::array_cache::tests`. Make `update_time_added` crate-visible for tests, use a closure-based `discard` hook, and run the same scripted asserts against a `FakeClock`-style `Clock` trait.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::array_cache::tests`. Vectors: index script 100/98/77/11111/22222/150..200/1000 and the final counter tuple. No fixtures.

## Open questions

none
