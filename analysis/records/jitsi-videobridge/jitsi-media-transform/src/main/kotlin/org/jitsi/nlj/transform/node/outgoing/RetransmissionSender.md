---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt
lang: kt
loc: 128
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-001, R-mx-006]
touchpoints: [RTP, NACK]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/ProbingDataSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/MidStamper.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8FrameProjection.java]]"
---

## Purpose

Rewrites a retransmitted RTP packet into its RTX form when the receiver negotiated RTX: adds the 2-byte original sequence number, then overwrites SSRC, payload type, and sequence number with the RTX stream's values. Without an RTX payload type or SSRC association, the packet is retransmitted unchanged (plain retransmission).

## In the system

It is the first node of the RTX pipeline in `RtpSenderImpl`, which re-enters the main RTP pipeline at `AbsSendTime` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpSenderImpl.kt:190-194). Two feeders push packets into it: `NackHandler` re-sends cached packets on incoming NACKs (RtpSenderImpl.kt:196; see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/NackHandler.kt]]), and `ProbingDataSender` re-sends cached packets as probing data (RtpSenderImpl.kt:235-237). The receive-side counterpart that issues NACKs is [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]. docs/02-media-plane.md:66-67 lists NACK serving and RTX as paired bridge features.

## Behavior notes

1. On payload-type changes, the node rebuilds a map from original payload type to `RtxPayloadType`, driven by each RTX type's `apt` parameter (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt:41, 52-61; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/format/PayloadType.kt:152-157).
2. `modify` counts a request, then looks up the RTX payload type for the packet's original payload type. A miss falls back to plain retransmission (RetransmissionSender.kt:66-70).
3. It then resolves the RTX SSRC via `getRemoteSecondarySsrc(ssrc, RTX)`. A miss also falls back to plain retransmission (RetransmissionSender.kt:71-72; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/StreamInformation.kt:61).
4. RTX sequence numbers come from a per-RTX-SSRC counter starting at 1 and incrementing per send (`merge(rtxSsrc, 1, sum)`) (RetransmissionSender.kt:77-80, 90).
5. `RtxPacket.addOriginalSequenceNumber` shifts the payload right by 2 bytes and writes the original sequence number after the header, per RFC 4588 (RetransmissionSender.kt:87; jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt:56-60).
6. The node then overwrites SSRC, payload type, and sequence number with the RTX stream values and resets the packet's payload verification (RetransmissionSender.kt:88-92; PacketInfo.kt:189).
7. Plain retransmission sends the packet byte-identical; only a counter differs (RetransmissionSender.kt:98-109). Duplicate sequence numbers on this path rely on the receiver-side SRTP no-replay rule (R-mx-001, docs/02-media-plane.md:49).
8. Node stats and JSON expose requested, RTX-sent, and plain-sent counters (RetransmissionSender.kt:111-125).

## Rust design

A sync `ModifierNode`. `struct RetransmissionSender { orig_pt_to_rtx: HashMap<u8, u8>, rtx_seq_nums: HashMap<u32, u16>, counters }`. The maps rebuild from the negotiated payload types exactly as upstream (fact 1); the `apt` link comes from the `protocol` payload-type model. The OSN insert is one right-shift of the payload within the pooled buffer plus a 16-bit write; keep it in place (S4). RTX sequence counter wraps naturally at `u16`. Plain retransmission stays a pass-through. Errors: none; a missing association is a defined fallback, not an error.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): two hash lookups, one 2-byte payload shift, no allocation, no locks, no syscalls per retransmission. At 10x scale (NACK storms) the memmove of up to ~1400 bytes per packet dominates; that memmove is required by the wire format. S4 applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache pooled buffers with 2 bytes of headroom before the payload so the OSN write needs no shift for packets known to be RTX candidates | Removes one payload memmove per retransmission | medium | Checklist item 2: upstream's own TODO suggests shifting the header left instead (RtxPacket.kt:57); headroom at buffer start is already an upstream pool convention (docs/10#2 S1), but only some cached packets become RTX, so the win is partial |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSenderTest.kt`: RTX rewrite of SSRC and payload type for an associated stream (lines 71-83) and unchanged pass-through without an association (lines 84-96). The test does not assert the OSN bytes or the RTX sequence counter; the port should add both assertions. No wire fixture required beyond the unit test (risk covered by the R-mx-001 SRTP replay rule tested at the SRTP layer).

## Open questions

none
