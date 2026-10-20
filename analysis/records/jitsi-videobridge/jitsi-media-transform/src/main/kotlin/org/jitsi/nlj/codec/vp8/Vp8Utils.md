---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vp8/Vp8Utils.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vp8/Vp8Utils.kt
lang: kt
loc: 94
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-002, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt]]"
---

## Purpose

Thin VP8 helpers over the `jitsi_modified` DePacketizer primitives: keyframe detection, keyframe height, spatial (simulcast) layer index from that height, and temporal layer index from the payload descriptor (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/codec/vp8/Vp8Utils.kt:23-93).

## In the system

The only main-tree caller is `Vp8Packet`: it computes `temporalLayerIndex` at parse time and falls back to `getHeightFromKeyFrame` for the overall simulcast layer index on keyframes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/codec/vp8/Vp8Packet.kt:119, 129-138). Those indices feed `RtpLayerDesc.getIndex` layer matching in the receive pipeline. This is codec-parse-only knowledge (R-mx-002) used for layer continuity in projection (R-mx-007). All bit-level work lives in [[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java]].

## Behavior notes

1. Height thresholds: 540 and up maps to layer 2 (HD), 360 and up to layer 1 (SD), any valid height above -1 to layer 0 (LD), otherwise -1 (Vp8Utils.kt:28-33, 50-55, 71-80).
2. Keyframe height is read at payload offset plus descriptor length plus the 3-byte VP8 payload header (Vp8Utils.kt:25, 58-69).
3. `getTemporalLayerIdOfFrame` delegates to `VP8PayloadDescriptor.getTemporalLayerIndex` in both the ByteBuffer and RtpPacket forms (Vp8Utils.kt:82-92).
4. `isKeyFrame(ByteBuffer)` delegates to `DePacketizer.isKeyFrame` (Vp8Utils.kt:35-36).
5. `getSpatialLayerIndexFromKeyFrame` (both overloads) has no main-tree callers; a grep over `jitsi-media-transform/src` and `jvb/src` finds only the definitions (Vp8Utils.kt:38-56, 71-80).

## Rust design

Fold these helpers into the Rust `bridge::codec::vp8` module as free functions over `&RtpPacket` (docs/07-rust-port-architecture.md#3.3 names codec context parsers as hand ports). Keep the thresholds and the offset arithmetic of facts 1-2 as named constants with unit tests on crafted keyframes. Skip the unused spatial-index functions (fact 5) or keep them behind `#[allow(dead_code)]` with a comment; `Vp8Packet` computes the same mapping itself via height. Parsing stays read-only on the packet buffer: no allocation, no copy (R-mx-002).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): zero allocations (pure arithmetic over borrowed buffers); zero copies; no locks or syscalls; at 10x scale nothing here grows. Technique: S4 discipline — parse into a borrowed view and never rewrite. The one cost worth noting: `Vp8Packet` computes `temporalLayerIndex` eagerly for every packet (Vp8Packet.kt:119); the port can keep it eager for exact parity, and the gain table below is the only accepted item.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep layer-index helpers as const-generic free functions with `#[inline]` | Lets the compiler fold the descriptor walk into the packet parse | low | Fixed-shape bit logic; a function call boundary is the only overhead (docs/10#2 S4) |

## Tests and fixtures

No upstream test file targets `Vp8Utils` directly. `decision: port` with empty `tests_to_port`: acceptance rides on the `Vp8Packet` tests and the DePacketizer port tests ([[jitsi-videobridge:jitsi-media-transform/src/main/java/org/jitsi_modified/impl/neomedia/codec/video/vp8/DePacketizer.java]] record lists them). Fixture need: VP8 keyframe RTP packets at 180p/360p/720p under `rtp/` to pin the height thresholds.

## Open questions

none
