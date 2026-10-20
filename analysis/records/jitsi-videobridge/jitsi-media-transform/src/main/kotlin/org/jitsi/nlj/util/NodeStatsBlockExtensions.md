---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt
lang: kt
loc: 56
kind: source
priority: 0
target: bridge
subsystem: media.observability
status: done
decision: adapt
risk: low
requirements: [R-mx-010]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt]]"
---

## Purpose

Two extension functions on `NodeStatsBlock` that register derived stats: `addMbps` computes megabits per second from a byte count and a duration, and `addRatio` computes the ratio of two named stats (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/NodeStatsBlockExtensions.kt:22-56).

## In the system

Both build on `NodeStatsBlock.addCompoundValue`, which stores a closure evaluated lazily when the stat is read or exported (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/NodeStatsBlock.kt:73-80). Users: `ArrayCache.getNodeStats` registers `hitRate` with `addRatio` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/ArrayCache.kt:266), and `Node`, `PacketLossNode`, and `PacketHandler` register Mbps and ratio stats (grep-verified users list, 2026-10-20). The values surface in `/colibri/stats` output (R-mx-010), so their names and formulas are observable.

## Behavior notes

1. `addMbps(name, bytesKey, durationMsKey)` registers a compound value that reads the two named stats and calls `Util.getMbps(bytes, Duration.ofMillis(ms))`; a missing bytes stat defaults to 0 and a missing duration stat defaults to 1 ms (NodeStatsBlockExtensions.kt:30-35).
2. `Util.getMbps` = `bytes * 8.0 / (millis * 1000)`; NaN maps to -1.0, which happens when the duration is 0 (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Util.kt:26-30).
3. `addRatio(name, numeratorKey, denominatorKey, defaultDenominator = 1)` registers a ratio; a missing numerator reads as 0, a missing denominator reads as `defaultDenominator`, and a denominator of 0 also falls back to `defaultDenominator` (NodeStatsBlockExtensions.kt:46-56).
4. Because both are compound values, the result reflects the state of the referenced stats at read time, not at registration time (NodeStatsBlock.kt:73-80).

## Rust design

Adapt into the Rust `NodeStatsBlock` port (its record decides the container shape; decision there is also `adapt`). Two changes:

- The two helpers become inherent methods `add_mbps(name, bytes_key, duration_ms_key)` and `add_ratio(name, numerator_key, denominator_key)` on the stats block type. Rust needs no extension functions because the type lives in the same crate.
- Kotlin's lazy closures become an enum `DerivedStat { Mbps { bytes_key, duration_ms_key }, Ratio { num_key, den_key, default_den } }` stored per name and evaluated on read. This keeps fact 4 (read-time evaluation) without storing function pointers, and keeps the stats block `Send`.

Keep the exact default rules of facts 1 and 3, including the -1.0 NaN mapping of fact 2, because downstream consumers may branch on it. `unverified`: whether any consumer actually reads -1.0.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): stats registration happens at node construction or per stats tick, not per packet; evaluation happens on stats export. Allocations: one closure (upstream) or one enum value (port) per registration. Copies: none. Locks: none beyond the stats block's own. Syscalls: none. At 10x scale: the number of derived stats is fixed per node. No technique from docs/10 sections 2, 3, or 4 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Control-path helper; runs per stats tick, not per packet |

## Tests and fixtures

No dedicated upstream test exists (no `NodeStatsBlockExtensionsTest`, verified by directory listing, 2026-10-20). Acceptance for the port: the stats-key parity test of the `NodeStatsBlock` port must include `hitRate` from `ArrayCache` and one Mbps stat, checking both the name and the numeric formula (facts 1 to 3). No fixtures.

## Open questions

- The full set of stat names produced through `addMbps` across all users is not enumerated here; the `Node`, `PacketLossNode`, and `PacketHandler` records own those names. Resolve when those records are written, then extend the parity test list.
