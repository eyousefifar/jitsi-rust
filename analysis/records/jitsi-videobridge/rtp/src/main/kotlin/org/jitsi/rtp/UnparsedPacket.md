---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/UnparsedPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/UnparsedPacket.kt
lang: kt
loc: 38
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: replace
risk: low
requirements: [R-mx-008, R-ar-003]
touchpoints: [RTP, DTLS]
rust_crates: [bytes]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/srtp/SrtpTransformer.kt]]"
---

## Purpose

The "bytes arrived, nothing parsed yet" leaf of the packet hierarchy. It wraps a datagram as a `Packet` so the receive pipeline can carry it before anyone decides what it is. It adds exactly one behavior: clone with RTP-shaped headroom.

## In the system

Constructed at the transport edge: `Endpoint` wraps incoming data channel and socket bytes (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/Endpoint.kt:477, 657) and `Relay` does the same for Octo (Relay.kt:398, 711). The SRTP layer retypes decrypted-but-not-yet-typed packets to it (SrtpTransformer.kt:217, 276). Retype to `RtpPacket` happens downstream in `RtpParser`.

## Behavior notes

1. Plain `Packet` subclass; a secondary constructor takes the whole array as `offset 0, length size` (UnparsedPacket.kt:21-27).
2. `clone()` calls `cloneBuffer(RtpPacket.BYTES_TO_LEAVE_AT_START_OF_PACKET)` — 10 bytes of headroom — with the comment that the clone's buffer might directly become an `RtpPacket` (UnparsedPacket.kt:29-37; constant at RtpPacket.kt:620).
3. No fields, no parsing, no payload-verification override; it inherits the default from Packet.kt:40-41.

## Rust design

Replace: `PacketKind::Unparsed` in the enum-tag design of [jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/Packet.kt]. Reason: the class has no state and one clone rule; a variant of one enum plus the shared clone function covers it. The 10-byte start headroom stays a named constant shared with the RTP clone path, because the headroom-for-retype trick (fact 2) is what keeps the parse step copy-free (R-ar-003).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): allocations per packet are the single wrapper object upstream and zero in the Rust design; copies are the clone-time `memcpy` only; no locks; no syscalls; at 10x scale nothing here breaks. Technique: none applies beyond the pool discipline already defined at the `Packet` level (docs/10#2 S1).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | The type is one enum variant in the Rust port; all opportunities live in the shared packet and pool records |

## Tests and fixtures

No dedicated upstream test; behavior is exercised by `SrtpTransformer` and pipeline tests. Clone-headroom acceptance rides on the `Packet` record's clone test: `UnparsedPacket.clone()` must produce offset 10.

## Open questions

none.
