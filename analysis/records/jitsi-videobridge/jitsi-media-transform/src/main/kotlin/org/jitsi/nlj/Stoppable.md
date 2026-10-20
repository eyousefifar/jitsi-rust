---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Stoppable.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Stoppable.kt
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
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiver.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
---

## Purpose

One-method lifecycle marker interface: `stop()` signals an object to stop accepting and processing work (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Stoppable.kt:18-20).

## In the system

Three types implement it through inheritance: `Node` (so every pipeline node is stoppable), `RtpReceiver`, and `RtpSender` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt:48; .../nlj/RtpReceiver.kt:29; .../nlj/RtpSender.kt:37). `Transceiver.stop` fans out to receiver, sender, and internal SRTP transformers (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:371-377).

## Behavior notes

1. The interface has no contract beyond "stop"; each implementer defines the semantics (Stoppable.kt:18-20).
2. For the sender, `stop()` clears `running`, after which queued packets are dropped and their buffers returned to the pool (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:254-261, 363-365). So stop is a hot-path gate, not just teardown.

## Rust design

No trait is needed. `stop()` becomes a method on the endpoint task handle: it closes the inbound channel and sets a flag the drain loop checks, so packets already in flight are dropped and their pooled buffers released by `Drop`. Keep the ordering of Transceiver.stop (receiver, sender, transformers). The observable behavior to preserve is fact 2: after stop, buffers are returned, never processed (R-mx-006).

## Performance opportunities

None applies. One flag check per packet is already the minimum (docs/10-performance-playbook.md#5 item 6).

## Tests and fixtures

No upstream test targets this interface. `decision: port` with empty `tests_to_port`: acceptance is a lifecycle test on the Rust transceiver — after `stop`, pushed packets return their buffers and no output handler fires.

## Open questions

none
