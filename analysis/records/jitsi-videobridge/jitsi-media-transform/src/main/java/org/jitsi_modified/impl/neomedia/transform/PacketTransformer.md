---
id: jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/transform/PacketTransformer.java
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/transform/PacketTransformer.java
lang: java
loc: 53
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: drop
risk: low
requirements: []
touchpoints: [RTP]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
---

## Purpose

A legacy libjitsi-style interface for packet transformation. Given a `Packet[]`, it can `transform` each packet, `reverseTransform` (restore) each packet, and `close` to release resources. Null elements must be ignored (jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/transform/PacketTransformer.java:28-53).

## In the system

Nothing in the tree implements, extends, or calls it. Verified by grep over all of `reference/jitsi-videobridge`: the only mention of `PacketTransformer` is the file itself. The live media path uses the NLJ node graph instead: fixed receive and send pipelines of typed nodes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:229-258; jitsi-videobridge:.../RtpSenderImpl.kt), as drawn in docs/02-media-plane.md#4.1 (docs/02-media-plane.md:100-118).

## Behavior notes

1. Three methods: `close()`, `reverseTransform(Packet[]) -> Packet[]`, `transform(Packet[]) -> Packet[]` (PacketTransformer.java:34, 43, 52).
2. Both array methods must ignore null entries, per the Javadoc (PacketTransformer.java:37-38, 48-49).
3. No class in the repository references this interface. Verified by grep. It is a leftover from the libjitsi `org.jitsi.impl.neomedia.transform` framework, copied into `jitsi_modified` and then superseded by the node pipeline.

## Rust design

Drop it. Reason: the interface has zero implementations and zero call sites in the upstream tree; the media path it was designed for was replaced by the NLJ transform-node pipeline, which is the architecture the Rust port follows anyway (docs/02-media-plane.md#4.1, docs/07-rust-port-architecture.md). Porting a dead array-based transform abstraction would add a second, unused pipeline model and its `Packet[]` semantics conflict with the pooled single-packet ownership discipline the port must keep (docs/10-performance-playbook.md#2 S1). The Rust bridge models pipeline stages as node structs consuming `PacketInfo`-style owned buffers, per the `RtpReceiverImpl`/`RtpSenderImpl` records.

## Performance opportunities

None applies. The interface never executes; there is no per-packet code to evaluate. Had it been live, its `Packet[]` in/out contract (one array allocation per stage) is exactly what docs/10-performance-playbook.md#5 item 1 rejects.

## Tests and fixtures

No test covers this interface and no fixture can exercise it, because no production code path reaches it. The node pipeline that replaces it is covered by the `RtpReceiverImpl`/`RtpSenderImpl` records' tests.

## Open questions

none
