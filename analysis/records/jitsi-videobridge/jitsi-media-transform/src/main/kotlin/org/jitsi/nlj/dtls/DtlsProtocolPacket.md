---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsProtocolPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsProtocolPacket.kt
lang: kt
loc: 28
kind: source
priority: 0
target: bridge
subsystem: media.transport
status: done
decision: drop
risk: low
requirements: []
touchpoints: []
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links: []
---

## Purpose

A typed wrapper for a raw DTLS record: a `Packet` subclass that adds no parsing and no fields. It exists so DTLS bytes can flow through the jitsi-rtp `Packet` type system.

## In the system

Nothing in the tree uses it. A repo-wide grep finds no reference outside its own file (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsProtocolPacket.kt:21-28 is the only hit). Real DTLS bytes reach the stack as raw `Buffer` arrays: `Endpoint`'s ICE callback classifies them with `looksLikeDtls` and calls `dtlsTransport.enqueueBuffer` without wrapping (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:470-476; jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PacketUtils.kt:27-32).

## Behavior notes

1. Constructor takes buffer, offset, length and forwards them to `Packet` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/dtls/DtlsProtocolPacket.kt:21-25).
2. `clone()` allocates a pooled buffer with zero headroom at the start and the standard `BYTES_TO_LEAVE_AT_END_OF_PACKET` at the end (DtlsProtocolPacket.kt:27; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt:51-60).

## Rust design

`decision: drop`. It is dead code upstream and the Rust port passes DTLS bytes as `bytes::BytesMut`/`&[u8]` views; str0m consumes raw datagrams. Dropping it removes no wire behavior.

## Performance opportunities

None applies. The class has no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

None. No upstream test covers it and no fixture can exercise it.

## Open questions

none
