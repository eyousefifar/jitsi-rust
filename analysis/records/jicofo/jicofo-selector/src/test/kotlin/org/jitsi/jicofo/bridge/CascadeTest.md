---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt
lang: kt
loc: 414
kind: test
priority: 2
target: focus
subsystem: control.topology
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]]"

---
## Purpose

Graph spec for the `Cascade` structure used for octo relaying: mesh membership, paths, distances, node removal, and repair.

## In the system

Builds single-mesh, two-mesh, and star topologies over a `TestCascade` to pin the generic `Cascade`/`CascadeNode`/`CascadeLink` protocol in [[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/Cascade.kt]].

## Behavior notes

1. A single mesh fully connects its nodes; removal of any node removes exactly n(n-1)/2 links and calls no callback (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt:67-133).
2. `getNodesBehind(from, via)` enumerates exactly the nodes reachable only through `via` (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt:89-98, 172-185).
3. `getPathsFrom` and `getDistanceFrom` give per-link parent pointers and hop counts; disconnected nodes report `Int.MAX_VALUE` (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt:99-121, 219-228).
4. Removing the core node splits the cascade into disconnected meshes; the removal callback receives them, and `validate()` fails until `CascadeRepair` links reconnect all components (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt:241-293).
5. Star topology: the core sits in no mesh itself (`getMeshNodes("A")` empty), leaves connect via it, distance between leaves is 2 (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt:296-369).

## Rust design

Port `Cascade` as a generic over node/link traits in `crates/focus::bridge::octo`. The removal callback returning a repair set maps to `remove_node(node, repair_fn) -> Vec<Repair>`; `validate` is a debug invariant checked in tests.

## Performance opportunities

Octo topologies are small (bridges, not endpoints); none applies beyond keeping BFS allocation-free for `getNodesBehind`.

## Tests and fixtures

decision: port. decision: port. Vectors: the three topology constructions and the repair/no-repair validation outcomes (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/CascadeTest.kt:241-293, 396-411).

## Open questions

none.
