---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/VlaExtension.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/VlaExtension.kt
lang: kt
loc: 129
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-004, R-mx-007]
touchpoints: [RTP, video-layers-allocation00]
rust_crates: []
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/extensions/VlaExtensionTest.kt"]
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt]]"
---

## Purpose

Parser for the Video Layers Allocation (VLA) RTP header extension (`video-layers-allocation00`, webrtc.org spec): per-stream spatial-layer bitmaps, per-(stream, spatial layer) target bitrate lists in LEB128, and optional resolution/framerate data. Read-only; the bridge never writes VLA.

## In the system

`VlaReaderNode` parses the extension per incoming packet and writes the decoded target bitrates, heights, and framerates into `MediaSourceDesc` layer descriptions (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/VlaReaderNode.kt:56-101). That feeds the bandwidth allocator's view of sender-side layer targets (R-mx-004 input side). It depends on `BitReader` for bit-level reads, LEB128, and cloning at byte-aligned offsets (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/BitReader.kt:35-41, 121-129).

## Behavior notes

1. Empty form: total length 1 with value 0 parses to an empty stream list (VlaExtension.kt:31-34).
2. Header bits: 2-bit RID (skipped), then ns = 2 bits + 1 stream count, then a 4-bit spatial-layer bitmap; bitmap 0 means explicit 4-bit bitmaps per stream follow, padded to a byte boundary when ns == 1 or ns == 3 (VlaExtension.kt:36-55).
3. Temporal-layer count bytes = ceil(total spatial-layer popcount / 4); a cloned `BitReader` reads them as 2-bit counts, byte-aligned (VlaExtension.kt:57-61; BitReader.clone requires byte alignment, BitReader.kt:35-41).
4. Per stream and per set spatial-layer bit: (bits(2) + 1) target bitrates, each LEB128-encoded in kilobits (VlaExtension.kt:63-85; LEB128 at BitReader.kt:121-129).
5. Optional resolution block, second pass over the same bitmaps: needs >= 40 remaining bits; writes width 16 bits + 1, height 16 bits + 1, maxFramerate 8 bits. A short tail silently leaves earlier layers' resolutions null (VlaExtension.kt:87-101). Height semantics: consumers use min(width, height) for portrait mode (VlaReaderNode.kt:93-103).
6. The parse is total: malformed input surfaces as exceptions from `BitReader` bounds checks (`check`/`require` in BitReader.kt) rather than typed errors; `VlaReaderNode` catches any Exception, logs a warning, and drops the update (VlaReaderNode.kt:62-67).
7. Result model: `ParsedVla = List<Stream>`, `Stream { id, spatialLayers }`, `SpatialLayer { id, targetBitratesKbps, res? }` (VlaExtension.kt:107-129).

## Rust design

`fn parse(buf: &[u8]) -> Result<ParsedVla, VlaError>` over a ported `BitReader`. Model: `struct Vla { streams: Vec<VlaStream> }`, `VlaStream { spatial_layers: Vec<VlaSpatialLayer> }`, `VlaSpatialLayer { id: u8, target_bitrates_kbps: Vec<u64>, res: Option<Resolution> }`. Port facts 1-5 bit-exactly; the two-pass structure (bitrates then resolutions) must be kept because the 40-bit gate applies to the second pass only (fact 5). Errors: a typed `VlaError` replaces fact 6's exception soup; the node port keeps the log-and-drop behavior. Allocation: parse runs per packet carrying VLA; prefer `SmallVec`-style storage or parse into a caller-provided scratch buffer, since VLA repeats on every packet of a stream (docs/10#5 item 1).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: several Vecs per parse (streams, layers, bitrate lists) plus the `buildList` (VlaExtension.kt:63-85). Reduce to one scratch allocation reused across packets.
2. Copies: none beyond the parsed scalars.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: VLA arrives on every packet of every sender that supports it; per-packet heap churn would show up in profiles. Nothing breaks first; it is pure waste.
6. Technique: S1-adjacent (reuse, not pooling).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse into a reusable scratch `Vla` owned by the endpoint's pipeline task | Removes all per-packet allocations for a repeat-every-packet extension | low | Task ownership (R-mx-006) makes a `&mut` scratch safe; docs/10#5 item 1 |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/extensions/VlaExtensionTest.kt` (note the test lives under `extensions/` despite the source being in `header_extensions/`). Also gate through `RemoteBandwidthEstimatorTest`-style node tests when porting VlaReaderNode. Fixture `rtp/`: captured VLA bytes for a 1-stream L1T2 and a 2-stream (simulcast) allocation with resolutions, plus the empty form.

## Open questions

- The spec allows an LEB128 bitrate up to 5 continuation bytes; `BitReader.leb128` loops 0..8 (BitReader.kt:121-129). Confirm whether corrupted multi-byte values can inflate memory through `targetBitratesKbps`; the count is bounded by bits(2)+1 so at most 4 entries per layer — resolve as "bounded by construction" when porting the tests.
