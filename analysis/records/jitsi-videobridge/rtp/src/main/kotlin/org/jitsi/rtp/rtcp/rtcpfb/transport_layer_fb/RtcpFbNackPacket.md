---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacket.kt
lang: kt
loc: 177
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-001, R-mx-006]
touchpoints: [RTCP-FB, NACK]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/RtcpFbNackPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/TransportLayerRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]"
---

## Purpose

Generic NACK (RFC 4585 section 6.2.1) packet: PT 205, FMT 1, a list of 4-byte PID/BLP blocks. PID is one missing sequence number; each BLP bit is a following missing number up to 16 ahead. Inbound NACKs trigger retransmissions from the packet cache; the bridge also builds NACKs toward its own senders (docs/02-media-plane.md:66).

## In the system

`NackHandler` type-tests `is RtcpFbNackPacket` and reads `missingSeqNums` to serve retransmissions (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt:52-57). `RetransmissionRequester` builds outbound NACKs with `RtcpFbNackPacketBuilder(mediaSourceSsrc, missingSeqNums)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt:191-197). `RtcpTermination` treats NACK as supported but locally handled (RtcpTermination.kt:76-80).

## Behavior notes

1. `numNackBlocks = (packetLength - HEADER_SIZE) / 4`, computed once at construction; `missingSeqNums` is lazy: decode all blocks, flatten, sort into a `SortedSet` (RtcpFbNackPacket.kt:52-62).
2. BLP decode: bit i set means `packetId + i + 1 (mod 2^16)` is missing (RtcpFbNackPacket.kt:145-155).
3. Builder: the sorted missing set is chunked so each chunk spans at most 16, then one NackBlock encodes per chunk (RtcpFbNackPacket.kt:77-84, 111-128).
4. BLP encode: `bitPos` runs 16 down to 1; a member at `packetId + bitPos` sets the bit (RtcpFbNackPacket.kt:161-175). The last iteration does not shift, so bit positions map 1:1.
5. The builder writes PT 205, FMT 1, media-source SSRC, then blocks (RtcpFbNackPacket.kt:92-103). Sender SSRC comes from the shared `RtcpHeaderBuilder`.
6. Gaps in the requested range become BLP zero bits on the wire, so a receiving cache must treat unset bits as not-requested (implied by facts 2 and 4).

## Rust design

`struct RtcpFbNackPacket` view with `missing_seq_nums(&self) -> impl Iterator<Item = u16>`; decode is allocation-free and sorted by construction (blocks are ascending within a chunk; sort the small chunk outputs with a fixed-size merge or `BTreeSet` only if callers need a set). Builder: `build_nack(media_source_ssrc: u32, missing: impl SortedIter)` replicating the 16-span chunking of fact 3, writing into a pooled buffer. Port the exact bit mapping of facts 2 and 4; it is the wire contract. `u16` sequence numbers everywhere.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): inbound NACKs burst under loss; decode runs per 4-byte block. Upstream allocates per access: the lazy list, its per-block lists, and the `SortedSet` (RtcpFbNackPacket.kt:55-62). Copies: metadata only. Locks: none. Syscalls: none. At 10x scale: a 125-block NACK (max size) decodes to up to 2032 numbers; the intermediate collections dominate, not the bit math.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Zero-allocation decode iterator (per-block ranges, no flattening) | Removes ~3 allocations per received NACK under loss bursts | low | `NackHandler` iterates once; ranges are already sorted (facts 1-2) (docs/10#2 S1) |
| Encode into a reusable scratch buffer instead of per-chunk `List` objects | Removes per-chunk list churn in the requester path | low | `RetransmissionRequester` builds one NACK per work tick (RetransmissionRequester.kt:191); chunking needs only (pid, blp) pairs (docs/10#5 item 1) |

## Tests and fixtures

Port `RtcpFbNackPacketTest.kt` (encode/decode round trips, wraparound, multi-block). Fixture `rtcp/nack.bin`: one multi-block NACK with wraparound across 0xFFFF.

## Open questions

- none.
