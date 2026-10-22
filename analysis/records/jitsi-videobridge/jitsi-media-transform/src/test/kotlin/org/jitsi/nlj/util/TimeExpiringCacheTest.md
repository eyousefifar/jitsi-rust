---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt
lang: kt
loc: 141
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TimeExpiringCache.kt]]"
---

## Purpose

Acceptance test for `TimeExpiringCache<K,V>(timeout 1 s, max 20, FakeClock)`: lazy expiry on insert, out-of-order insertion pruning, and the max-size eviction rule.

## In the system

Tests `TimeExpiringCache` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TimeExpiringCache.kt]]).

## Behavior notes

1. `get` never expires: an entry past its timeout is still returned until the next `insert` triggers pruning (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt:42-60).
2. Pruning on insert removes everything older than the timeout: 10 inserts 1 s apart leave only the last (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt:61-85).
3. Out-of-order inserts stop pruning at the first too-new entry: inserting 1@0, 3@400ms, 2@900ms, then 4@1100ms leaves 1 expired but 2 and 3 alive even though 3 is older than 2 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt:100-121).
4. Max size 20 evicts by key order: inserting 1..20 then 21..30 leaves 11..30 (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TimeExpiringCacheTest.kt:122-139).

## Rust design

Port as `crates/bridge::util::time_expiring_cache::tests` over the Rust cache with an injected `Clock`. Keep `set_time`-driven scenarios (the out-of-order case needs absolute times 0/400/900/1100 ms).

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::time_expiring_cache::tests`. Vectors: the 0/400/900/1100 ms out-of-order script and the 20-cap eviction ranges. No fixtures.

## Open questions

none
