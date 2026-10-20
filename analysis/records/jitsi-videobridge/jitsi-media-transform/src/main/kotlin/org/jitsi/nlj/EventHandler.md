---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/EventHandler.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/EventHandler.kt
lang: kt
loc: 20
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Event.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
---

## Purpose

One-method interface: `handleEvent(event: Event)`. It is the common type that lets `Transceiver` push a control event into any pipeline object without knowing its concrete class.

## In the system

Implementers: `RtpReceiver` and `RtpSender` declare it in their supertype list (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt:26-30; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt:34-38), and `Node` declares it so every pipeline node can receive events (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:48). `Transceiver` calls `handleEvent` on the sender and receiver (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:228-229, 246). `RtpReceiverImpl` implements it by walking the node tree with `NodeEventVisitor` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:308-310).

## Behavior notes

1. The interface has a single method `handleEvent(event: Event)`. It imposes no threading contract; implementations decide (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/EventHandler.kt:18-20).
2. `Node` overrides `handleEvent` as a no-op by default; subclasses opt in (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:97-100).

## Rust design

No trait object needed. In `bridge::pipeline` (docs/07-rust-port-architecture.md#4), each pipeline node gets a method `fn handle_event(&mut self, event: &PipelineEvent) {}` with a default no-op impl on the node trait. The receiver walks its node chain and calls it, mirroring `NodeEventVisitor` (RtpReceiverImpl.kt:309). Static dispatch through the chain keeps this off any vtable. Events stay ordered with packets because both are consumed by the single endpoint task (R-mx-006).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): one call per signaling change, zero on the packet path. Allocations, copies, locks, syscalls: none attributable to this interface. 10x scale: unaffected. No technique from docs/10 sections 2-4 applies; "none applies" because this file is a dispatch seam, not a data path.

## Tests and fixtures

No dedicated upstream test. `decision: port` with reason: the interface is one method; its behavior is exercised by the consumers' ported tests (`RtpReceiverNoNewBufferTest`, `MediaSourceDescTest`). No fixtures.

## Open questions

- none
