---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorTopologyStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorTopologyStrategy.kt
lang: kt
loc: 99
kind: source
priority: 0
target: focus
subsystem: control.topology
status: done
decision: port
risk: medium
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: [tracing]
perf_items: 1
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt"
fixtures_needed: ["colibri2/relay-create"]
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleMeshTopologyStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Bridge.kt]]"
---
## Purpose

Cascade topology strategy for visitors mode. Participant bridges form one core mesh ("0"); visitor bridges attach as satellite trees, placed by region and load (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorTopologyStrategy.kt:22). It also repairs the cascade after bridge failures. Selected via `jicofo.bridge.topology-strategy` (BridgeConfig.kt:95-98). Mesh ids label the Octo relays signalled in `conference-modify@jitsi:colibri2` (docs/06-topology.md#conformance rows 19-20).

## In the system

Called by `ColibriV2SessionManager`: `connectNode` on session creation, then `addNodeToMesh` (ColibriV2SessionManager.kt:646-652); `repairMesh` via `removeNode` when a removed node bridged two or more meshes (ColibriV2SessionManager.kt:218-225; Cascade.kt:136-148). Node classification uses `Colibri2Session.visitor` (Colibri2Session.kt:67-68). Distances come from `Cascade.getDistanceFrom` (Cascade.kt:306-326). Bridge state (`correctedStress`, `isOverloaded`, `region`) from [jicofo:.../Bridge.kt].

## Behavior notes

1. Mesh ids are decimal strings from a mutable counter starting at 1; `nextMesh()` increments it (VisitorTopologyStrategy.kt:24-26). Mesh "0" is reserved for the core (`CORE_MESH`, VisitorTopologyStrategy.kt:96-98). The counter is per-conference state, not global.
2. Non-visitor nodes join the core mesh with the first existing session as attach point (possibly null for the first node) (VisitorTopologyStrategy.kt:57-61).
3. A visitor node on an empty cascade gets a new mesh and no attach point (VisitorTopologyStrategy.kt:63-67). The upstream TODO asks whether a core bridge should be added too; behavior today: no.
4. `pickConnectionNode` scores each existing node by (distance to nearest non-visitor node, then `correctedStress`) using a stable sort, then returns: first non-overloaded node in the joining node's region; else first non-overloaded; else first in-region; else the first existing node overall (VisitorTopologyStrategy.kt:28-55).
5. Distance semantics: hop count through the cascade to a node satisfying `!visitor`; `Int.MAX_VALUE` if unreachable; the found path may not be the shortest when several exist (Cascade.kt:301-305). Links on the same mesh are not traversed (Cascade.kt:321-324), so distance counts satellite-tree hops toward the core.
6. `repairMesh` picks the disconnected block containing any non-visitor node as the core; if none, the first block is treated as core (upstream TODO: add a core?) (VisitorTopologyStrategy.kt:81-84).
7. Every other disconnected block reconnects with one new link: `connect = it.first()` (upstream TODO: "Should I try to be smarter here?"), target chosen by `pickConnectionNode` against the core, and a fresh mesh id (VisitorTopologyStrategy.kt:86-91).

## Rust design

A `VisitorTopologyStrategy` struct holding a `Cell<u32>` mesh counter (or the counter lives in the manager and is passed in; prefer the counter inside the strategy and construct one strategy per conference to match fact 1). `connect_node` and `repair_mesh` implement the `TopologySelectionStrategy` trait ([jicofo:.../TopologySelectionStrategy.kt] record) over a `CascadeView` borrowed snapshot. Reproduce facts 2-7 exactly, including the arbitrary `first()` choice in fact 7 — wire-visible relay topology follows from it. Port the two upstream TODOs as recorded open questions, not as behavior changes (fact 3, fact 6-7). Sorting must be stable (Rust `sort_by_key` is stable) to keep the stress tiebreak deterministic. Keep `getDistanceFrom`'s non-shortest-path quirk (fact 5) or prove test equivalence before "fixing" it. `risk: medium` because repair-path behavior is subtle and untested upstream.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Compute all node distances in one BFS/DFS pass instead of `getDistanceFrom` per existing node in `pickConnectionNode` | O(V+E) instead of O(V*(V+E)) per visitor attach | low, only if result equivalence is proven (fact 5 path quirk) | Checklist item 5: cascades are small (tens of bridges), so this is hygiene, not a bottleneck; correctness of ordering outranks the win |

No packet-path technique applies (control plane, per bridge attach/repair). At 10x scale the cascade stays small; nothing here breaks first.

## Tests and fixtures

No upstream test names this strategy. Port `CascadeTest.kt` for the mesh mechanics, then write Rust tests for: core-mesh joins, visitor satellite placement per fact 4's priority order, first-visitor-on-empty-cascade, and repair per facts 6-7. Fixture `colibri2/relay-create` (shared with [jicofo:.../colibri/Colibri2Session.kt] record) covers the relay IQ this topology produces.

## Open questions

1. Fact 3: should a visitor-only conference also get a core bridge? Upstream TODO. Resolve by checking visitors-mode deployments; any change alters relay topology on the wire. blocked: upstream TODO: whether a visitor-only conference also gets a core bridge — product call (changes relay topology on the wire)
2. Fact 7: `it.first()` picks an arbitrary reconnect node within a block. Upstream TODO. Resolve by deciding a deterministic rule (for example the block's node closest to the core) before porting repair tests. blocked: upstream TODO: deterministic reconnect-node rule within a block — product call (record the chosen rule before repair tests)
