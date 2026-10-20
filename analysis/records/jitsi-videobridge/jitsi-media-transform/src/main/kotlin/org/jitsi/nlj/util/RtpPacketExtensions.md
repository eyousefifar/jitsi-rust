---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RtpPacketExtensions.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RtpPacketExtensions.kt
lang: kt
loc: 35
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: port
risk: medium
requirements: []
touchpoints: [RTP, RTX]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt]]"
---

## Purpose

One extension function on `RtpPacket`: `shiftPayloadRight(numBytes)` moves the RTP payload to the right inside the packet buffer, growing the buffer when needed, and increases the packet length. It makes room in front of the payload for a two-byte field (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RtpPacketExtensions.kt:21-35).

## In the system

The only caller is `RtxPacket`: when the bridge converts an RTP packet into a retransmission packet, it shifts the payload right and writes the original sequence number into the opened two bytes (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/RtxPacket.kt:19, 58). This runs on the retransmission send path, once per retransmitted packet, inside the endpoint's ordered sender pipeline.

## Behavior notes

1. `shiftPayloadRight(numBytes)` first calls `grow(numBytes)` so the buffer can hold the shift (RtpPacketExtensions.kt:30).
2. The copy hardcodes a two-byte shift: `arraycopy(buffer, payloadOffset, buffer, payloadOffset + 2, payloadLength)` then `length += 2`. The `numBytes` parameter is ignored (RtpPacketExtensions.kt:32-34).
3. The only caller passes 2, so the hardcoded value and the parameter agree in practice (RtxPacket.kt:58).
4. Upstream TODO: when `grow` must allocate a new buffer, the payload is copied twice; the common case is expected to have spare capacity (RtpPacketExtensions.kt:27-29).

## Rust design

A method on the Rust `RtpPacket` backed by `bytes::BytesMut`: `shift_payload_right(&mut self, num_bytes: usize)` implemented as `reserve(num_bytes)` plus `copy_within(payload_offset..payload_offset+payload_len, payload_offset + num_bytes)` and `length += num_bytes`. Fixes fact 2 by honoring `num_bytes`; safe because the sole caller passes 2 (fact 3) and the ported test pins the behavior. Buffer headroom comes from the bridge buffer pool (docs/10-performance-playbook.md S1), so `reserve` almost never reallocates, which addresses the upstream TODO of fact 4. No async, no errors beyond capacity arithmetic (use checked adds and panic-free indexing).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: one potential buffer reallocation per call when capacity is short (fact 4). With pool headroom kept at `BYTES_TO_LEAVE_AT_START_OF_PACKET`-style margins the count is zero.
2. Copies: one `memmove` of the payload, unavoidable for an in-buffer shift. The grow-path double copy of upstream does not exist with `BytesMut::reserve` + `copy_within`.
3. Locks: none.
4. Syscalls: none.
5. At 10x scale: retransmission bursts multiply this path; reallocation there would fragment the pool first. Pool headroom prevents it.
6. Techniques S1 (pool with headroom) and S4 (in-place edit inside the pool buffer) apply.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Pool headroom sized for +2 bytes so `reserve` never reallocates on the RTX path | Removes per-retransmission allocation and the double copy | low | retransmissions cluster in loss bursts; allocation churn there is pure waste (docs/10#2 S1) |
| In-place `copy_within` inside the pool buffer, no intermediate buffer | One copy instead of two on the grow path | low | zero-copy rewrite discipline for projected packets (docs/10#2 S4) |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RtpPacketExtensionsKtTest.kt`. It exercises the shift on synthetic packets. No wire fixture needed; the RTX end-to-end shape is covered by the `RtxPacket` record's tests.

## Open questions

- Whether any code path can call `shiftPayloadRight` with a value other than 2. Grep found only `RtxPacket.kt:58`. Resolve by re-grepping when the transform tree records are complete. Currently unverified beyond that caller.
