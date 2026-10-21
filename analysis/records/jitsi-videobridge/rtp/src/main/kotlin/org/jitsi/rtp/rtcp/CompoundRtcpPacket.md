---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt
lang: kt
loc: 114
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTCP SR, RTCP RR, RTCP SDES, RTCP BYE, RTCP XR, RTCP report block]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
---

## Purpose

Models one RTCP compound datagram: a sequence of RTCP SR/RR/SDES/BYE/XR and feedback sub-packets in one buffer. It parses the datagram into typed sub-packets and builds compounds for sending. The compound is itself an `RtcpPacket` whose buffer is the whole datagram (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt:22-28).

## In the system

This is step two of the inbound RTCP path (docs/02-media-plane.md:120-122, SRTCP decrypt, compound parsing, RTCP termination). `CompoundRtcpParser` wraps this class as a pipeline node (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt:24-35). `RtcpTermination` iterates `packets` and dispatches on the sub-packet types (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:55-58). Outbound, `RtcpRrGenerator` builds the periodic RR compound with `createWithMtu` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt:135). Octo relays extract SSRCs by walking the same list (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:911).

## Behavior notes

1. `packets` is lazy; first access runs `parse` over the whole datagram (CompoundRtcpPacket.kt:28).
2. Parse loop: while at least 8 bytes remain, parse one sub-packet with `RtcpPacket.parse`, advance by that sub-packet's length (CompoundRtcpPacket.kt:32-47). Trailing bytes fewer than 8 are silently ignored.
3. Fail-closed per datagram: an `InvalidRtcpException` at any offset throws `CompoundRtcpContainedInvalidDataException`, so the whole compound is rejected, not just the bad tail (CompoundRtcpPacket.kt:37-41; confirmed by jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt:61-97).
4. Building (`invoke`) concatenates sub-packet bytes into one pooled buffer with 20 bytes of tail room for a later SRTCP auth tag (CompoundRtcpPacket.kt:49-60; room size `BYTES_TO_LEAVE_AT_END_OF_PACKET` from Packet.kt:67 (companion 62-68)).
5. `createWithMtu` chunks sub-packets so each compound stays at or under `mtu` (default 1500); a single oversized sub-packet gets its own compound (CompoundRtcpPacket.kt:62-68, chunkMaxSize 81-102).
6. `clone` copies the buffer and reparses lazily (CompoundRtcpPacket.kt:71).
7. The empty compound is representable; `invoke` of an empty list makes a zero-length compound. No caller does this (unverified beyond the rtp tree).

## Rust design

`parse_compound(buf: &[u8]) -> Result<Vec<RtcpPacket>, ParseError>`: loop with the 8-byte minimum, borrow every sub-packet as a view into the datagram slice. Fail the whole call on the first bad sub-packet (fact 3). `build_compound(packets: &[RtcpPacket], mtu: u16) -> Vec<Vec<u8>>` mirrors `createWithMtu` plus the auth-tag tail room as an explicit capacity. The lazy `packets` list disappears; Rust parsing is eager. Upstream's `Packet` inheritance (buffer, offset, length triple) becomes borrowed slices or owned `bytes::Bytes` at the SRTCP boundary.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations are one list plus one object per sub-packet per datagram (CompoundRtcpPacket.kt:28, 35); the data itself is never copied on parse (sub-packets share the buffer). No locks, no syscalls. At 10x scale this runs per RTCP datagram, about two orders of magnitude below the RTP packet rate, so the win is bounded.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrowed sub-packet views, no per-sub-packet allocation | Removes one heap object per RTCP sub-packet | low | Parse shares the datagram buffer already; the port must not regress it (docs/10#2 S4) |
| Single-pass MTU chunking into a reusable buffer | Avoids the intermediate `List<List>` of `chunkMaxSize` (CompoundRtcpPacket.kt:81-102) | low | Two passes and nested lists per sent compound are pure waste; one pass over lengths suffices |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacketTest.kt` (78 lines): compound build round-trip keeps class and length per sub-packet (lines 31-43), invalid data throws `CompoundRtcpContainedInvalidDataException` (44-49), 200 small RRs split into 2 compounds under the default MTU (51-56). Add `fixtures/rtcp/` compound datagrams (SR+RR and a malformed tail) per the parser record's fixture need.

## Open questions

- No version check guards the compound loop beyond `RtcpPacket.parse` type validation; a stream of valid-looking garbage with types in 192..223 parses as unsupported packets. Confirm with the reviewer whether the port should also enforce version 2 (RFC 3550 section 6.1) at the compound boundary.
