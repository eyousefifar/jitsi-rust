---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt
lang: kt
loc: 100
kind: test
priority: 2
target: bridge
subsystem: media.util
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TreeCache.kt]]"
---

## Purpose

Acceptance test for `TreeCache` (cache window 16): ordered keyed store whose `getEntryBefore(n)` lookup lazily expires entries far outside the window.

## In the system

Tests `TreeCache<Dummy>(16)` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TreeCache.kt]]). `getEntryBefore` returns the entry with the greatest key <= n.

## Behavior notes

1. Empty cache returns null for any lookup, size 0 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt:34-41).
2. With one entry at 5: found by lookups at 10, at 5 itself, and at 10000 — a single entry never expires; lookups below it return null (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt:42-59).
3. Two entries (5, 10): lookup at 13 gives 10, at 8 gives 5, at 25 gives 10 and keeps 5 alive because it is the only value outside the window; but a lookup at 30 (two window-spans past) expires 5 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt:60-80).
4. Inserting newer keys (40, then 15) prunes only older entries and preserves in-window ones; final shape {10, 15, 30} with size 3 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt:81-98).

## Rust design

Port as `crates/bridge::util::tree_cache::tests` over a `BTreeMap`-backed implementation. Mirror the lazily-expire-on-lookup semantics exactly: expiry happens during `get_entry_before`, driven by how far the query key is past the newest key.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::tree_cache::tests`. Vectors: the key scripts {5}, {5,10}, {5,10,40}, {5,10,15,30} with the exact expected lookup results above. No fixtures.

## Open questions

none
