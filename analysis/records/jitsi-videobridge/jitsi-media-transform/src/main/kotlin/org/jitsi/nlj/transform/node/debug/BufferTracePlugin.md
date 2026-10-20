---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/BufferTracePlugin.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/BufferTracePlugin.kt
lang: kt
kind: source
loc: 32
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: drop
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/NodePlugin.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
---

## Purpose

A `NodePlugin` that prints, for every packet leaving every node, the identity hash code of the backing array plus its offset and length. It exists to find nodes that silently swap or resize a packet's buffer during debugging sessions.

## In the system

Plugins are invoked by `Node.next()`: when `PLUGINS_ENABLED`, every plugin observes each packet between nodes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:106-118). The only main-tree reference is a commented-out registration in `Transceiver` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:400); nothing registers it at runtime. The Kotlin bug class it detects, a buffer swapped without the pipeline noticing, is documented on `PacketInfo` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt:169-191).

## Behavior notes

1. `observe` prints `array trace @<node>: <identityHashCode> offset <o> length <l>` to stdout via `println` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/debug/BufferTracePlugin.kt:25-30).
2. It is a stateless singleton (companion object implementing `NodePlugin`); installation is manual mutation of the static `Node.plugins` set (BufferTracePlugin.kt:23-31; Node.kt:143-145). No configuration toggles it. unverified: no test or production path registers it (grep over the tree found only the commented-out line).

## Rust design

Drop this class. Reason: it is unwired debug scaffolding with zero wire-visible behavior, and Rust makes its target bug unrepresentable: a packet is one owned pooled buffer handle, and swapping it is a visible move of the handle, not a hidden mutation of a shared array. The equivalent diagnostic, if ever needed, is a `tracing::trace!` line in the pipeline runner that logs buffer-pointer, offset, and length between stages, gated by a compilation or runtime trace flag. No port, no test, no fixture.

## Performance opportunities

None applies: the plugin never runs unless manually installed (docs/10-performance-playbook.md#5, checklist item 6).

## Tests and fixtures

None. Nothing to port (see Rust design).

## Open questions

- none
