---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/TccHeaderExtension.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/header_extensions/TccHeaderExtension.kt
lang: kt
loc: 45
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-003]
touchpoints: [RTP, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNode.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
---

## Purpose

Codec for the transport-wide-cc (TCC) RTP header extension: a 2-byte big-endian sequence number assigned per outgoing media packet. Get and set only.

## In the system

Outgoing: `TccSeqNumTagger` gets or adds the extension on every video packet, writes the next TCC sequence number, and notifies the transport-cc engine (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/TccSeqNumTagger.kt:41-56). Incoming: `TccGeneratorNode` reads nothing here — it builds feedback packets; the raw read side is used by `TransportFeedbackAdapter` when matching received transport feedback against media (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt). This extension is the join key between the media path and the congestion-control path (docs/02-media-plane.md R-mx-003).

## Behavior notes

1. The data is exactly 2 bytes, big-endian (`DATA_SIZE_BYTES = 2`, TccHeaderExtension.kt:33; get/set at 35-43).
2. There is no bounds or range validation; the caller must size the extension to 2 bytes. `TccSeqNumTagger` does so via `addHeaderExtension(tccExtId, DATA_SIZE_BYTES)` (TccSeqNumTagger.kt:42-44 opens the modify arm; the call is at :49).
3. The header comment points at the draft-holmer transport-wide-cc-extensions-01 spec, section 2.2, whose layout includes 2 zero padding bytes in some renderings; the class reads/writes only the 2 data bytes (TccHeaderExtension.kt:22-29).
4. The counter producing the values lives in the tagger node (`currTccSeqNum`, starting at 1), not here (TccSeqNumTagger.kt:33, 49-55).

## Rust design

`fn get_seq(buf: &[u8]) -> u16` and `fn set_seq(buf: &mut [u8], seq: u16)` using `u16::from_be_bytes`. No error path: 2-byte slices are guaranteed by the extension-sizing contract, `debug_assert` only. The TCC counter and its wraparound belong to the tagger node's port, not this module.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: zero. 2. Copies: zero. 3. Locks: none. 4. Syscalls: none.
5. At 10x scale: one 2-byte store per outgoing video packet. Nothing to improve.
6. Technique: none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | A single in-place 16-bit write on an already-sized slot; nothing to remove (docs/10#5 item 1-2) |

## Tests and fixtures

No dedicated upstream test. `TccGeneratorNodeTest` covers the extension through feedback generation (jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/incoming/TccGeneratorNodeTest.kt). Add a 2-line round-trip unit test in the Rust extension module. Pure logic; no fixture needed (`fixtures_needed` empty).

## Open questions

- none
