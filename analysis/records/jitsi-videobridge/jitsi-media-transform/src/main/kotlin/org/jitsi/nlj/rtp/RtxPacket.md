---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt
lang: kt
loc: 62
kind: source
priority: 0
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: medium
requirements: [R-mx-001, R-mx-007]
touchpoints: [RTP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt"]
fixtures_needed: ["rtp/rtx-packet.bin"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RtpPacketExtensions.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/SsrcAssociationType.kt]]"
---

## Purpose

Wire-level helpers for RTP retransmission streams (RFC 4588 section 4): read, remove, and add the 2-byte Original Sequence Number (OSN) that sits between the RTP header and the retransmitted payload. All functions mutate the packet buffer in place.

## In the system

Incoming: `RtxHandler` detects RTX by payload type and SSRC association, skips pure-padding RTX (`payloadLength - paddingSize < 2`), reads the OSN, removes it, and restores the original sequence number, payload type, and SSRC (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtxHandler.kt:73-93). Outgoing: `RetransmissionSender` looks up the RTX payload type and SSRC, adds the OSN, then overwrites SSRC/PT/sequence number with the RTX stream values; without RTX it falls back to a plain retransmission (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/outgoing/RetransmissionSender.kt:65-108). Plain retransmission of duplicate sequence numbers must survive SRTP decryption (R-mx-001).

## Behavior notes

1. `getOriginalSequenceNumber` reads the big-endian 16-bit value at `offset + headerLength`, the first payload bytes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt:40-41; layout diagram at RtxPacket.kt:26-37).
2. `removeOriginalSequenceNumber` moves the whole RTP header 2 bytes to the right inside the same buffer (`arraycopy` of `headerLength` bytes), then `offset += 2; length -= 2`. The cached header fields stay valid because the bytes moved with the offset (RtxPacket.kt:47-54). The upstream comment calls this safe but fragile (RtxPacket.kt:49-50).
3. `addOriginalSequenceNumber` shifts the payload 2 bytes right (which may grow the buffer), then writes the current sequence number as OSN at `offset + headerLength` (RtxPacket.kt:56-60). `shiftPayloadRight` grows capacity as needed and copies `payloadLength` bytes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RtpPacketExtensions.kt:25-35).
4. Upstream flags the add direction as an optimization candidate: shift the header left into the start headroom instead of moving the payload (RtxPacket.kt:57; headroom constant at jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt:613-620).

## Rust design

Free functions on the pooled packet view in `bridge::pipeline`: `rtx_original_sequence_number(&RtpView) -> u16`, `rtx_remove_original_sequence_number(&mut RtpView)`, `rtx_add_original_sequence_number(&mut RtpView, osn: u16)`. Keep both directions as in-place edits on the `BytesMut` (S4): removal stays a small header memmove; addition shifts the header left into the existing 10-byte start headroom when present (fact 4's own TODO), growing only when headroom is absent — never moving the payload. The fragile cached-header coupling disappears because the Rust view recomputes `header_length` from the offset after the shift, or keeps it explicit in the struct. Errors: none upstream; a malformed 1-byte RTX payload is rejected earlier by the caller's padding check (RtxHandler.kt:73-77), which the port must keep.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): (1) no allocation upstream in the happy path, but `shiftPayloadRight` can realloc (RtpPacketExtensions.kt:27-31); headroom-first removes even that. (2) removal copies ~12-20 header bytes; addition copies the whole payload — the copy the headroom removes. (3) No locks. (4) No syscalls. (5) At 10x, NACK storms multiply these copies per retransmission. (6) S4 directly.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Add-OSN via header shift left into start headroom (upstream TODO, fact 4) instead of payload shift right | Removes a full payload memmove (and possible realloc) per retransmitted packet | low: wire bytes identical; must keep headroom invariant | docs/10#2 S4: the pool already pays for headroom; not using it to avoid a ~1 KB copy is waste |

## Tests and fixtures

Port `RtxPacketTest.kt`: OSN read (0xDEAD = 57005), OSN removal leaves the exact payload, OSN addition round-trips the packet's own sequence number (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/RtxPacketTest.kt:41-61). Add a Rust case for the headroom path (add after remove on the same buffer). Fixture `rtp/rtx-packet.bin`: one RTX packet per RFC 4588 (header + OSN + VP8 payload) — the risk: medium gate wants a wire fixture.

## Open questions

- `shiftPayloadRight` hardcodes `2` as the copy distance while taking `numBytes` as a parameter (RtpPacketExtensions.kt:33). Latent upstream bug for any other argument; the Rust port takes `n` and shifts by `n`. Confirm no other caller relies on the quirk when the RtpPacketExtensions record is written.
