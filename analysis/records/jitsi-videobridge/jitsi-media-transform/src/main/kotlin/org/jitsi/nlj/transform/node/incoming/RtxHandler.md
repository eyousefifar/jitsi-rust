---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt
lang: kt
kind: source
loc: 108
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["rtp/rtx-packet.bin"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]]"
---

## Purpose

Unwraps incoming RTX retransmissions (RFC 4588) so the pipeline sees the original media packet. It reads the original sequence number (OSN), shifts the RTP header over it, and rewrites SSRC, payload type, and sequence number to the primary values. Non-RTX packets pass through untouched.

## In the system

`RtpReceiverImpl` constructs it as the first node of the video receive path, before `DuplicateTermination` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:249-250). It looks up the RTX payload type map and the RTX-to-primary SSRC mapping in the endpoint's `ReadOnlyStreamInformationStore` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt:37, 49, 65; store at jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:50-80). The SSRC pair comes from signaled RTX associations on `RtpEncodingDesc` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpEncodingDesc.kt:56-58). Unwrapped packets later flow through [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ResumableStreamRewriter.kt]].

## Behavior notes

1. `rtxPtToRtxPayloadType` maps RTX payload type byte to `RtxPayloadType`, rebuilt on every payload-type change; `associatedPayloadType` reads the mandatory `apt` parameter (RtxHandler.kt:44-59; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt:152-157). A packet that is neither a known RTX payload type nor a known RTX SSRC passes through unchanged (RtxHandler.kt:64-65).
2. Drop cases. A packet with `shouldDiscard` set is dropped before RTX interpretation: SRTP may have skipped decryption, so the OSN bytes are gibberish, and RTX sequence continuity does not matter (RtxHandler.kt:66-73). A payload shorter than 2 bytes plus padding is RTX padding; dropped and counted (RtxHandler.kt:76-80). The OSN is the first two payload bytes after the RTP header (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt:40-41).
3. Unwrapping is in place: the header is copied 2 bytes right inside the same buffer, then offset advances and length shrinks by 2. Upstream calls this mutation of the shared buffer "safe but fragile" because cached header fields stay valid (RtxPacket.kt:44-53).
4. The handler then writes OSN to sequence number, `apt` to payload type, and the primary SSRC to SSRC; `resetPayloadVerification` follows (RtxHandler.kt:85-92). Counters surface in node stats (RtxHandler.kt:96-105).

## Rust design

Port as a sync stage in the per-endpoint receive pipeline (R-mx-006). State: `HashMap<u8, RtxPayloadType>` rebuilt on payload-type events, plus counters. Drop cases are fact 2. The endpoint task owns the store view, so the concurrent map becomes a plain map. Unwrap in place on the pool buffer (`copy_within` for the 2-byte shift, then seq/pt/ssrc edits through the view), per the S4 zero-copy rule (docs/10-performance-playbook.md#2). The missing-`apt` case becomes an ingest-time error, so the hot path cannot panic.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Plain `HashMap` owned by the endpoint task instead of `ConcurrentHashMap` | Removes per-packet concurrent-map probe | low | S3: R-mx-006 already serializes per-endpoint processing; the concurrent map defends against nothing (docs/10#5 items 1, 3) |
| View-based unwrap: adjust offset/length and reinterpret; memmove only when the buffer is shared | Removes the header memmove on the owned-buffer path | medium | S4: zero allocations and one wire-mandated copy today; the copy exists only because upstream reuses one `ByteArray` across typed views (docs/10#5 items 1-2) |

## Tests and fixtures

No upstream unit test covers `RtxHandler` (unverified: none found in `jitsi-media-transform/src/test/`). Gate the port with a Rust unit test driven by `rtp/rtx-packet.bin`, a hand-built RFC 4588 section 4 packet, asserting facts 1-4 byte-for-byte. This plan justifies the empty `tests_to_port` (docs/11 section 3.1 rule 2).

## Open questions

- Which packets reach fact 2 undecrypted with `shouldDiscard` set is defined in `SrtpTransformer` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt); resolve when porting the SRTP node.
