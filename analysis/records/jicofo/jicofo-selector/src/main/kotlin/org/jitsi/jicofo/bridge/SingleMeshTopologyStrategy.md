---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleMeshTopologyStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleMeshTopologyStrategy.kt
lang: kt
loc: 36
kind: source
priority: 0
target: focus
subsystem: control.topology
status: done
decision: port
risk: low
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: [tracing]
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorTopologyStrategy.kt]]"
---

## Purpose

Default cascade topology strategy. It places every bridge node of a conference into one fully-connected mesh, always named "0" (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleMeshTopologyStrategy.kt:22). The shipped default is `topology-strategy = SingleMeshTopologyStrategy` (jicofo-selector/src/main/resources/reference.conf:58). The mesh id labels the Octo relays created between bridges (`conference-modify@jitsi:colibri2`, relay elements; docs/06-topology.md#conformance row 20).

## In the system

`ColibriV2SessionManager` calls `config.topologyStrategy.connectNode(this, session)` whenever a bridge session is newly created for the conference, then applies the result with `addNodeToMesh` (ColibriV2SessionManager.kt:646-652; configured via BridgeConfig.kt:95-98). `repairMesh` is invoked through `removeNode` when a removed node bridged two or more meshes (ColibriV2SessionManager.kt:218-225; Cascade.kt:107-149). `addNodeToMesh` links a new node to every node already carrying that mesh id (Cascade.kt:100-104), so mesh "0" grows as a full clique, satisfying `validateMesh` connectivity (Cascade.kt:236-252).

## Behavior notes

1. `connectNode` ignores its `node` argument and returns `TopologySelectionResult(cascade.sessions.values.firstOrNull(), "0")`: any existing node as the attach point, mesh "0" (SingleMeshTopologyStrategy.kt:24-25). For the first node, `existingNode` is null and `addNodeToMesh` just inserts it (Cascade.kt:74-76).
2. `repairMesh` asserts it can never be called — a single mesh cannot split — and returns an empty set (SingleMeshTopologyStrategy.kt:27-35). The caller only invokes repairs when the removed node carried two or more distinct mesh ids (Cascade.kt:136-148), which this strategy never produces. unverified: whether any deployment can mix mesh ids via configuration; within this strategy it cannot.

## Rust design

A `SingleMeshStrategy` unit struct implementing the `TopologySelectionStrategy` trait ([jicofo:.../TopologySelectionStrategy.kt] record). `connect_node` returns `(first_session_in_cascade, MeshId::CORE)` where `MeshId::CORE = "0"` (share the constant with `VisitorTopologyStrategy`'s core mesh, VisitorTopologyStrategy.kt:96-98). `repair_mesh` maps the upstream `assert(false)` to `unreachable!`-style handling with a `tracing::error!` and returns an empty repair set rather than panicking in production; a panic here would take down the focus for one conference's consistency bug. The mesh id is a plain `String`/newtype carried into relay creation on [jicofo:.../colibri/Colibri2Session.kt].

## Performance opportunities

None applies. Called once per bridge added to a conference (checklist item 5: cost is one `HashMap::values().next()`; irrelevant at any scale). The clique growth cost lives in `addNodeToMesh`, covered by [jicofo:.../Cascade.kt].

## Tests and fixtures

No upstream test names this strategy. Port `CascadeTest.kt`, which exercises `addNodeToMesh`/`removeNode`/`validate` — the mechanics this strategy relies on. Add a Rust test that every added node lands in mesh "0" and `repair_mesh` is never required.

## Open questions

none
