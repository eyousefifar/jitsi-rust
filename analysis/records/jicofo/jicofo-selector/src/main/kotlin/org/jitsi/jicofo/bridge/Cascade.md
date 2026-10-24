---
id: jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt
repo: jicofo
path: jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt
lang: kt
loc: 326
kind: source
priority: 0
target: focus
subsystem: control.bridge-selection
status: done
decision: port
risk: medium
requirements: [R-fc-005]
touchpoints: ["conference-modify@jitsi:colibri2"]
rust_crates: []
perf_items: 0
tests_to_port:
  - "jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt"
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/TopologySelectionStrategy.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/SingleMeshTopologyStrategy.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt]]"
---
## Purpose

`Cascade.kt` defines a generic graph model for multi-bridge (Octo) topologies: bridges are nodes keyed by relay id, relay connections are links, and links belong to meshes (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt:23-46). It provides mesh construction, node removal with partition repair, traversal, and validation. It is bridge-agnostic; nothing here touches XMPP.

## In the system

`Colibri2Session` implements `CascadeNode` and its `Relay` implements `CascadeLink` (jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:70, 530). `ColibriV2SessionManager` implements `Cascade`: `sessions` is its per-conference session map, and `addLinkBetween` sends the `createRelay` Colibri2 requests (ColibriV2SessionManager.kt:167-169, 545-566). The topology strategies ([jicofo:.../TopologySelectionStrategy.kt], [jicofo:.../SingleMeshTopologyStrategy.kt]) drive add/remove; docs/06-topology.md feature 20 (multi-bridge relays, cascades) places this at M8.

## Behavior notes

1. `Cascade.sessions` maps relay id (nullable) to node; `CascadeNode.relays` maps the remote relay id to the link; `CascadeLink` carries `relayId` and `meshId` (Cascade.kt:26-46).
2. `addNodeToMesh`: into an empty cascade, the node is just inserted; into a one-node cascade, the two nodes get a link (an `existingNode` argument, if given, must be that node); otherwise the new node is linked to every node of the given mesh. If no node has that mesh yet, `existingNode` is required and must already be in the cascade; the new mesh starts from it (Cascade.kt:65-105).
3. `removeNode` removes the node, checks every backlink for consistency (node indexed under `relayId`, reciprocal link present with matching `relayId`), and removes the partner's backlink (Cascade.kt:107-134).
4. If the removed node's links spanned two or more meshes, it was a cut vertex: the cascade computes the disconnected partitions with `getNodesBehind` and calls `repairFn(cascade, partitions)` to produce new links, then applies them (Cascade.kt:136-148).
5. `getNodesBehind(from, toward)` returns all nodes reachable without traversing a link of the same mesh as the traversed link; this is the "behind" relation used for partition computation (Cascade.kt:151-190).
6. `validate` walks from an arbitrary first node, checks per-node link symmetry and per-mesh completeness (every mesh node links to every other with the same `meshId`), rejects multiple paths to a node, and requires every node reachable; it throws `IllegalStateException` on violation. An empty cascade is valid (Cascade.kt:212-299).
7. `getDistanceFrom(node, predicate)` returns hops to the first node satisfying the predicate via depth-first traversal that does not re-cross the same mesh; the result is not guaranteed shortest (Cascade.kt:301-326).
8. `CascadeRepair` bundles `(node, other, meshId)` for links produced by `repairFn` (Cascade.kt:48-52).

## Rust design

Port as a generic topology module in `crates/focus`, independent of XMPP: `trait CascadeNode { fn relay_id(&self) -> Option<&str>; fn relays(&self) -> &HashMap<String, RelayLink>; }` or, simpler and closer to the single concrete use, one concrete `CascadeGraph<N>` keyed by relay id with link storage `(mesh_id, remote)` — the abstraction has exactly one production instantiation, so generics add cost without reuse. The Kotlin extension functions become free functions taking `&mut CascadeGraph`.

Preconditions expressed with `require`/`check` become `Result<_, TopologyError>`; `validate` returns `Result<(), Vec<TopologyError>>` so callers (tests, topology strategies) choose to panic or log. `repairFn` becomes a closure `FnMut(&mut CascadeGraph, &[HashSet<NodeId>]) -> Vec<(NodeId, NodeId, MeshId)>`. Keep the not-shortest-path DFS semantics of `getDistanceFrom` exactly; the topology strategy's choices depend on it.

## Performance opportunities

None applies: these algorithms run on topology changes only (bridge added to or removed from a conference), never per packet or per stanza (docs/10-performance-playbook.md#5 items 1-5). Cascade sizes are tens of nodes at most. Recursion depth is bounded by cascade diameter; an iterative stack is acceptable if review prefers it, with identical results.

## Tests and fixtures

Port `CascadeTest.kt` wholesale: it defines `TestCascade`/`TestCascadeNode`/`TestCascadeLink` doubles and covers add/remove/repair/validate (jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt:28-62). These tests are the acceptance gate for the module. No wire fixtures.

## Open questions

1. Whether `ColibriV2SessionManager`'s repair closure adds links in both directions itself (upstream `addLinkBetween` creates both relays with initiator flags, ColibriV2SessionManager.kt:559-560). Resolve when porting the manager; affects who owns symmetry. Currently unverified. resolved: upstream addLinkBetween creates both relays with initiator flags (ColibriV2SessionManager.kt:559-560); the port's repair closure must create both directions itself, as the record assumes
