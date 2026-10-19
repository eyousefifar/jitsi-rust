---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt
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
rust_crates: []
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleMeshTopologyStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/VisitorTopologyStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
---

## Purpose

Abstract base for cascade topology strategies plus the `TopologySelectionResult` data class (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt:22-36). A strategy decides where a newly created bridge session attaches in the conference's bridge cascade, and how a cascade is repaired after a bridge failure. Implementations: [jicofo:.../SingleMeshTopologyStrategy.kt] (default) and [jicofo:.../VisitorTopologyStrategy.kt].

## In the system

`BridgeConfig.topologyStrategy` instantiates the implementation by reflection from `jicofo.bridge.topology-strategy` (BridgeConfig.kt:95-98, 110). `ColibriV2SessionManager` is the only caller: `connectNode` runs when a session is newly created, followed by `addNodeToMesh(session, meshId, existingNode)` (ColibriV2SessionManager.kt:646-652); `repairMesh` runs via `removeNode` when a removed node bridged two or more meshes (ColibriV2SessionManager.kt:218-225, Cascade.kt:136-148). `Colibri2CascadeRepair` is a typealias for `CascadeRepair<Colibri2Session, Colibri2Session.Relay>` (ColibriV2SessionManager.kt:1127; Cascade.kt:48-52: `node`, `other`, `meshId`).

## Behavior notes

1. `connectNode(cascade, node)` returns a `TopologySelectionResult` with `existingNode` (attach point, nullable for the first node) and `meshId` (TopologySelectionStrategy.kt:26, 33-36).
2. `repairMesh(cascade, disconnected)` receives the set of disconnected node-sets produced by `removeNode` and returns the new links to create (TopologySelectionStrategy.kt:27-30; Cascade.kt:140-146).
3. `addNodeToMesh` enforces the contract: a new mesh id requires a non-null `existingNode` that is already in the cascade (Cascade.kt:89-99). A strategy returning a fresh mesh id with a null attach point on a non-empty cascade violates this and panics.

## Rust design

A `TopologySelectionStrategy` trait in `crates/focus`: `connect_node(&self, cascade: &CascadeView, node) -> TopologySelectionResult` and `repair_mesh(&self, cascade: &CascadeView, disconnected) -> Vec<CascadeRepair>`. `TopologySelectionResult { existing_node: Option<NodeId>, mesh_id: String }` and `CascadeRepair { node: NodeId, other: NodeId, mesh_id: String }` mirror facts 1-2. The trait borrows a read view of the cascade graph (sessions, relays, mesh membership, bridge region/stress/visitor flags) instead of the concrete manager, so strategies stay pure functions and testable without XMPP. The manager applies results exactly as upstream does (ColibriV2SessionManager.kt:648-652). No crates beyond std; keep it dependency-free.

## Performance opportunities

None applies. Interface definition only; per-added-bridge control-plane frequency (checklist item 5: no cost at any scale).

## Tests and fixtures

No dedicated upstream test file. Port `CascadeTest.kt` for the graph mechanics this trait's contract depends on; add Rust trait-level tests for the `addNodeToMesh` contract in fact 3.

## Open questions

none
