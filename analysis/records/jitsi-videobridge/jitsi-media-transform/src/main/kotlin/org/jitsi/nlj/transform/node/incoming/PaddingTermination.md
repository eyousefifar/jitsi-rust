---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/PaddingTermination.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/PaddingTermination.kt
lang: kt
loc: 68
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006, R-mx-007]
touchpoints: [RTP]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/Node.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/DiscardableDiscarder.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
---

## Purpose

Strips RTP padding from every received RTP packet, in place. A packet whose payload becomes empty after stripping is marked `shouldDiscard` so the discarders downstream can drop it while masking the sequence-number gap.

## In the system

`RtpReceiverImpl` places one instance on the RTP path, after SRTP decryption and the statistics tracker, before the media-type demux; audio and video both pass through it (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:233-235). Padding removal must precede bitrate tracking, which the `RtpLayerDesc.updateBitrate` comment states explicitly (jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt:173). The drop itself happens later in `DiscardableDiscarder.kt` on both media paths (RtpReceiverImpl.kt:240, 252).

## Behavior notes

1. Only packets with the RTP padding bit set are touched; all others pass without change (PaddingTermination.kt:35-38).
2. `removePadding` truncates the packet length by the padding size, floors the length at the header length, and clears the padding bit in the RTP header byte in place. No bytes move (PaddingTermination.kt:64-68; jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:68-70).
3. After stripping, `resetPayloadVerification` recomputes the debug verification string because the payload boundary moved (PaddingTermination.kt:40; PacketInfo.kt:185-191).
4. A packet with zero payload length after stripping increments the padding-only counter and sets `packetInfo.shouldDiscard = true`; it still flows on so the discarder can hide its loss (PaddingTermination.kt:42-45).
5. Counters `numPaddedPacketsSeen` and `numPaddingOnlyPacketsSeen` are exposed in node stats and JSON stats (PaddingTermination.kt:51-61).

## Rust design

Transformer node: `struct PaddingTermination { padded_seen: u64, padding_only_seen: u64 }` calling `remove_padding(&mut RtpPacket)` on the borrowed packet view. `remove_padding` is a method on the Rust `RtpPacket` (parse-once view over the pool buffer): read the padding count byte at the buffer end, shrink the packet length (S4 in-place edit), clear the header P bit, and re-derive the payload bounds. Keep the exact floor-at-header-length rule of fact 2. The debug verification string is a test-only feature; in Rust it becomes a debug-assert or a `cfg(test)` hook instead of per-packet state.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations zero; copies zero (length shrink only); locks none; syscalls none; at 10x scale nothing grows but two counters. Technique: S4 (in-place header/length edit inside the pooled buffer).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep stripping as a length adjustment on the pooled buffer, never a copy or reallocation | Zero-cost padding removal on every padded packet | low | Padding sits at the buffer tail; truncation is two integer writes (docs/10#2 S4) |

## Tests and fixtures

`decision: port` without `tests_to_port`: no dedicated upstream test exists. Cover in the receive-pipeline test: a padded packet with payload keeps its payload and loses the padding bytes; a padding-only packet reaches the discarder with `shouldDiscard` set; a non-padded packet is untouched. Fixture: one padded RTP packet in `fixtures/rtp/`.

## Open questions

- Whether any downstream node depends on the padding-only packet still flowing through (rather than dropping here) beyond the discarders, for example the retransmission requester on the video path. The pipeline order implies the discarders are the only consumers; resolve when porting `RetransmissionRequester.kt` integration.
