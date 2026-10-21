---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt
lang: kt
loc: 98
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTCP-FB, transport-cc, PLI, FIR, REMB, NACK, CCFB]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/UnsupportedRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/PayloadSpecificRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/transport_layer_fb/TransportLayerRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt]]"
---

## Purpose

Abstract base of every RFC 4585 RTCP feedback packet. It reinterprets the RTCP report-count field as FMT and owns the "SSRC of media source" field. Its `parse` companion is the FMT-level dispatcher that turns PT 205/206 buffers into NACK, TCC, CCFB, FIR, PLI, REMB, or `UnsupportedRtcpFbPacket` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt:72-96).

## In the system

`RtcpPacket.parse` routes any packet whose type is in `RtcpFbPacket.PACKET_TYPES` (205, 206) here (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt:92). The compound RTCP parser node forces that parse in the receive pipeline (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt:38-41), and `RtcpTermination` type-tests the resulting subtypes to forward or drop them (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:60-93). docs/02-media-plane.md:63-70 lists the family: NACK, REMB, transport-cc feedback, PLI and FIR. The subclass tree: `TransportLayerRtcpFbPacket` (205) and `PayloadSpecificRtcpFbPacket` (206); the unknown-type fallback for non-FB RTCP types is `UnsupportedRtcpPacket` (RtcpPacket.kt:96-99).

## Behavior notes

1. Wire layout (RFC 4585 section 6.1): V/P/FMT, PT, length, sender SSRC, media-source SSRC, then FCI (RtcpFbPacket.kt:33-49).
2. `mediaSourceSsrc` reads/writes the 4 bytes right after the fixed header, in place (RtcpFbPacket.kt:56-58, 62-70).
3. `HEADER_SIZE = RtcpHeader.SIZE_BYTES + 4` (12 bytes); `FCI_OFFSET = HEADER_SIZE` (RtcpFbPacket.kt:62-64).
4. Dispatch is by (PT, FMT): 205/1 NACK, 205/15 TCC, 205/11 CCFB, 206/4 FIR, 206/1 PLI, 206/15 REMB; every other FMT becomes `UnsupportedRtcpFbPacket`; any other PT throws (RtcpFbPacket.kt:72-96).
5. Constructors of all subclasses only capture `(buffer, offset, length)`; field reads happen later against the live buffer. Nothing is copied at parse time.

## Rust design

One `enum RtcpFbPacket { Nack(...), Tcc(...), Ccfb(...), Fir(...), Pli(...), Remb(...), Unsupported { pt: u8, fmt: u8 } }` over borrowed `&[u8]` slices (or `bytes::Bytes` when ownership is needed). `parse(buf) -> Result<RtcpFbPacket, InvalidRtcp>` mirrors fact 4 exactly. Unknown FMT is a variant, not an error; unknown PT is an error, because the caller `RtcpPacket::parse` already guarantees 205/206. Zero-copy: accessors read from the slice in place, like every packet in this crate (docs/07-rust-port-architecture.md#3.3 `bridge::rtcp`). No heap allocation at dispatch time.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): this runs once per received FB RTCP packet, not per RTP packet. Allocations: zero (pure arithmetic plus a match). Copies: zero. Locks: none. Syscalls: none. At 10x scale: the match is O(1); nothing breaks. The upstream Kotlin allocates one subclass object per FB packet; the Rust enum avoids that.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Enum dispatch over boxed subclass objects | Removes one heap allocation per received FB packet | low | FB packets arrive per ~100 ms per endpoint (TCC) but NACK/PLI bursts multiply; a match beats a virtual call and an allocation (docs/10#2 S1) |

## Tests and fixtures

`CompoundRtcpPacketTest.kt` exercises compound parsing including FB members. Fixture `rtcp/`: one wire sample per FMT (NACK, TCC, CCFB, FIR, PLI, REMB, one unsupported FMT) to gate dispatch. The per-packet tests listed in the subclass records are the real acceptance gates.

## Open questions

- Whether unknown FMT should log once per (PT, FMT) pair rather than per packet; upstream logs per packet in `RtcpTermination` (RtcpTermination.kt:88-92). Resolve when porting the termination node.
