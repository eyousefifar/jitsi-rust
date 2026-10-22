---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt
lang: kt
loc: 74
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: medium
requirements: [R-mx-008, R-mx-006]
touchpoints: [RTP, RTCP, DTLS, STUN]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: ["rtp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/util/PacketUtils.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/PacketExtensions.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
---

## Purpose

RFC 7983 first-byte demultiplexing for packets: `looksLikeRtp`, `looksLikeRtcp`, and `looksLikeDtls`. Three pure predicates over the first two bytes. This is the branch that decides whether a datagram entering the bridge is media, control, or a DTLS handshake.

## In the system

The receive pipeline branches on these predicates: `RtpReceiverImpl` installs `PacketPredicate(Packet::looksLikeRtp)` before the RTP chain and `PacketPredicate(Packet::looksLikeRtcp)` before the RTCP chain (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:214, 265). Transit stats classify with them (PacketTransitStats.kt:84, 93), and the Octo relay routes with them (Relay.kt:613, 623). DTLS is detected twice: this predicate on wrapped packets, and a raw-array twin `looksLikeDtls(buf, off, len)` in jvb (PacketUtils.kt:27) used directly on transport buffers at Endpoint.kt:472 and Relay.kt:392. Both implement the same RFC 7983 range. This implements the single-port demux model, R-mx-008.

## Behavior notes

1. Ranges per RFC 7983 section 7: DTLS is first byte 20..63, RTP/RTCP is 128..191, RTCP payload types are second byte 192..223 (PacketExtensions.kt:24-48). STUN (0..3), ZRTP (16..19), and TURN channel data (64..79) have no predicate here.
2. `looksLikeRtp`: length at least `RtpHeader.FIXED_HEADER_SIZE_BYTES` (12, RtpHeader.kt:55), first byte in 128..191, second byte not in 192..223 (PacketExtensions.kt:50-58).
3. `looksLikeRtcp`: length at least `RtcpHeader.SIZE_BYTES` (8, RtcpHeader.kt:52), first byte in 128..191, second byte in 192..223 (PacketExtensions.kt:60-67).
4. `looksLikeDtls`: length at least 1 and first byte in 20..63 (PacketExtensions.kt:69-74).
5. The predicates read `buffer[offset]` directly — the packet-view fields, not a parsed header (PacketExtensions.kt:55-56, 64-65, 73).
6. RTCP payload types live in 200-204 (SR is 200, RtcpSrPacket.PT); the 192..223 second-byte check is the upstream RFC 7983 range contract and admits non-RTCP values in between (PacketExtensions.kt:24-48).

## Rust design

Port as three free functions over a byte slice:

- `fn looks_like_rtp(b: &[u8]) -> bool { b.len() >= 12 && (128..=191).contains(&b[0]) && !(192..=223).contains(&b[1]) }` and the RTCP/DTLS twins. Inclusive ranges with `..=`, exact constants 12/8 from the header modules.
- In the Rust packet model (`PacketKind` enum per [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]) these become the demux step that assigns the initial kind; the parse pipeline keeps them as cheap guards where upstream used `PacketPredicate`.
- The raw-array DTLS twin (fact: PacketUtils.kt:27) collapses into the same function taking `&[u8]`; upstream's duplication exists only because Kotlin cannot call the packet extension on raw bytes.
- STUN/ZRTP/TURN classification stays in the transport demux layer, which owns the full RFC 7983 table (R-mx-008); these functions are the media-side subset.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero (two byte loads and range compares, facts 2-4). Rust keeps zero.
2. Copies: zero.
3. Locks: none. Runs inside the endpoint's ordered task (R-mx-006).
4. Syscalls: none.
5. At 10x scale: cost is two predictable branches per packet; nothing breaks.
6. Technique: none of S1-S9 applies directly; this code is already the zero-cost shape S4 assumes.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Demux on the raw datagram slice once, before any packet construction | Removes one wrapper construction per non-media datagram and one redundant check | low | Checklist item 1: upstream constructs a packet before classifying on some paths; the port classifies first (docs/10#2 S4, R-mx-008) |

## Tests and fixtures

No dedicated upstream unit test exists for this file; `tests_to_port` is empty and the reason is that the three predicates are covered indirectly by the receive-pipeline tests of `RtpReceiverImpl` and the end-to-end harness. Required fixture (`rtp/`): one datagram each of RTP, RTCP, DTLS, and STUN to pin the boundaries (especially second byte 192..223 vs plain RTP). A boundary unit test in Rust (first byte 127/128/191/192, second byte 191/192/223/224) should be written even though upstream lacks one.

## Open questions

- `RTCP_PACKET_TYPE_RANGE` is `public` in upstream — check whether any other module (Octo relay, stats) depends on the exported constant so the Rust port exposes it at the same scope. Resolve by grepping importers of `RTCP_PACKET_TYPE_RANGE` in a second pass. Currently `unverified`.
