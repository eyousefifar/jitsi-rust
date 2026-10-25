---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt
lang: kt
loc: 220
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: adapt
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: [serde_json]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StringBufferExtensions.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt]]"
---
## Purpose

A generic stats tree: a named block holding `Long`/`Double`/`String`/`Boolean` leaves, nested child blocks, and lazily evaluated compound values (ratios of other leaves). It aggregates sibling blocks by summing numeric leaves, pretty-prints with indentation, and serializes to JSON (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt:23-220).

## In the system

It is the universal debug-state currency: every pipeline `Node` produces one via `getNodeStats`, and `Node` aggregates per-class stats by summing class instances (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:218, 231, 297). About 36 files reference it across `jitsi-media-transform` and `jvb`; for example `SrtpTransformerNode` reports its error counters through it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/SrtpTransformerNode.kt:124-139). The output feeds the transceiver debug state and the stats surfaces of R-mx-010.

## Behavior notes

1. Numbers are normalized on insert: integral types promote to `Long`, floating types to `Double`; other `Number` implementations are dropped (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt:37-39, 138-142).
2. Compound values are closures evaluated at read time against the block, so they reflect the latest leaves (NodeStatsBlock.kt:78-86, 158-161).
3. `aggregate` sums numeric leaves pairwise with Long/Double promotion, overrides non-numeric or mismatched leaves with the newer value, copies compound closures, and increments the `_aggregates` counter (NodeStatsBlock.kt:104-132).
4. `prettyPrint` indents children by two spaces per level (NodeStatsBlock.kt:144-163).
5. `toJson` emits nested objects for child blocks and resolves compound values inline (NodeStatsBlock.kt:168-187).
6. `fromJson` rebuilds a block from a map or Jackson `ObjectNode`, recursing into nested objects (NodeStatsBlock.kt:198-218).

## Rust design

Adapt to `serde_json::Value` plus a builder: `NodeStatsBlock` becomes an owned `serde_json::Map<String, Value>` with helper methods `add_number`, `add_string`, `add_bool`, `add_block`, `add_compound_value(id, fn(&Map) -> f64)`. Compound values become entries in a side `HashMap<String, fn>` resolved at serialization time. Keep the aggregation semantics of fact 3 exactly (numeric sum with type promotion, override otherwise, `_aggregates` counter), because `Node`'s per-class rollup depends on them. JSON numbers make the Long/Double promotion automatic. The pretty-printer becomes a `serde_json::to_string_pretty` variant with the two-space indent, or a small custom writer if the exact layout matters for log diffs.

This is an adapt, not a port: the closure registry and Jackson types are JVM-shaped, but every observable output (JSON keys, aggregation sums, counter) must stay identical so upstream debug dumps remain comparable.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): stats blocks are built on demand for debug queries, not per packet; the per-packet counters that feed them live elsewhere (e.g. `SrtpTransformerNode` counters). Item 6 applies only to the query path:

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Build the block tree only when the debug state is requested (lazy snapshot of counters) | Zero steady-state allocation for stats | low | Upstream already builds per query in `Node.getNodeStats`; keeping counters separate from formatting preserves that (docs/10#5 item 1) |

## Tests and fixtures

No upstream unit test targets this file. The port covers it with unit tests for promotion (fact 1), aggregation (fact 3), and JSON round-trip (facts 5-6). That is the written reason for an empty `tests_to_port` (docs/11 section 3.1 rule 2).

## Open questions

1. Whether any consumer depends on the exact `prettyPrint` whitespace for log parsing. Resolve by grepping `jvb` for `prettyPrint` consumers during the observability port; currently unverified. resolved: no consumer parses prettyPrint whitespace (grep over jvb = none); the port may format freely as long as the key names match
