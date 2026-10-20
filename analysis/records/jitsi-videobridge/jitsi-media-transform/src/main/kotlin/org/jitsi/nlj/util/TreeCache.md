---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TreeCache.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TreeCache.kt
lang: kt
loc: 62
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: medium
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt]]"
---

## Purpose

A keyed history for sparse integer indices that answers "the most recent entry at or before this index" and keeps itself bounded: below a window of `minSize` behind the highest seen index, at most one entry survives (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/TreeCache.kt:22-28).

## In the system

Built for AV1 dependency-descriptor history: `Av1DDParser.TemplateHistory` holds `TreeCache<Av1DdInfo>(minHistory)` and is constructed with `TEMPLATE_HISTORY_SIZE` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/av1/Av1DDParser.kt:50, 146-148). That history is what lets the parser resolve template references for out-of-order or retransmitted AV1 packets, part of the AV1 projection rules of R-mx-007. No other consumer exists. Verified by grep of the whole clone.

## Behavior notes

1. Storage is a `TreeMap<Long, T>` plus `highestIndex` starting at -1 (TreeCache.kt:30-32).
2. `insert(index, value)` puts the entry and updates the retention state (TreeCache.kt:34-38).
3. `getEntryBefore(index)` updates the retention state with the query index, then returns `floorEntry(index)`, that is, the entry with the greatest key at or below the index (TreeCache.kt:40-43).
4. `get(index)` is an exact-key lookup with no state update (TreeCache.kt:45).
5. Retention: raise `highestIndex` to the max seen (including query indices, via facts 2 and 3); then, of the entries with key below `highestIndex - minSize`, keep only the one with the largest key and drop the rest (TreeCache.kt:47-58).
6. `highestIndex` only rises: a lookup for an index beyond the current max makes that index current, but a lookup for an old (below-max) index never does. The `headMap.size > 1` guard keeps the sole straggler from being pruned on such a call (TreeCache.kt:41-42, 47-50).

## Rust design

`struct TreeCache<T> { map: BTreeMap<i64, T>, highest_index: i64, min_size: i64 }` with the same three operations. Fact 5's prune becomes: let `cutoff = highest_index - min_size`; collect keys `< cutoff`; if there are two or more, remove all but the largest. Implement with `range(..cutoff)` and keep the last key. `getEntryBefore` is `range(..=index).next_back()`. Behavior parity matters: the AV1 parser's ability to answer for slightly-out-of-window indices depends on fact 5 keeping exactly one straggler. Owned by the AV1 receive parser inside the endpoint task; no locks, no async.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: one BTreeMap entry insert per packet on the AV1 path; prune removes nodes. Count cannot be zero, but the map stays bounded at `minSize + 2` entries.
2. Copies: one move of the value into the map.
3. Locks: none.
4. Syscalls: none.
5. At 10x scale, AV1 streams with heavy reordering hit the straggler rule hardest; memory stays O(minSize).
6. None of S1-S9 applies directly; bounded-size discipline is the relevant first-principles point.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the map bounded (minSize + 2 entries) via the exact upstream prune rule | Predictable memory per AV1 stream | low | unbounded history would grow with every seq; upstream's one-straggler rule is the tested bound (docs/10#5 item 5) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/TreeCacheTest.kt`. It covers insert, floor lookups, and the retention window. No fixtures needed; integration coverage comes from the AV1 DD parser tests.

## Open questions

- `TEMPLATE_HISTORY_SIZE`'s numeric value lives in `Av1DDParser`; its record owns it. This record only needs the window semantics. unverified here.
