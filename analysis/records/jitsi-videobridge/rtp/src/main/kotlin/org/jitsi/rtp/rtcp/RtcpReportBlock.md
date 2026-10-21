---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt
lang: kt
loc: 150
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP report block, RTCP SR, RTCP RR]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlockTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSrPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpRrPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt]]"
---

## Purpose

Models one 24-byte RTCP report block (RFC 3550 sections 6.4.1/6.4.2): source SSRC, fraction lost, cumulative packets lost, extended highest sequence number, interarrival jitter, last SR timestamp, and delay since last SR (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlock.kt:27-50). It is a plain value object with static byte-level get/set helpers, shared by SR and RR.

## In the system

`RtcpSrPacket.reportBlocks` and `RtcpRrPacket.reportBlocks` parse `reportCount` blocks from the packet buffer via `fromBuffer` (RtcpSrPacket.kt:146-150; RtcpRrPacket.kt:56-60). `RtcpRrGenerator` constructs blocks with the cycle-plus-sequence secondary constructor when generating the bridge's periodic RR (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpRrGenerator.kt:100-115). `EndpointConnectionStats.processReportBlock` reads `ssrc`, `lastSrTimestamp`, and `delaySinceLastSr` to compute RTT against its SR sent-time map (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/stats/EndpointConnectionStats.kt:129-177). The Octo `Relay` collects `ssrc` values (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:918-920).

## Behavior notes

1. Field layout, offsets from block start: SSRC 0, fraction lost 4, cumulative lost 5 (3 bytes), extended highest seq 8, jitter 12, LSR 16, DLSR 20; `SIZE_BYTES = 24` (RtcpReportBlock.kt:88-97).
2. Secondary constructor folds `seqNumCycles` and `seqNum` into `extendedHighestSeqNum = (cycles shl 16) + (seqNum as short)`, forced positive (RtcpReportBlock.kt:51-68). The low half is re-signed through `Short`, so a seq above 32767 still lands correctly in 16 bits.
3. `seqNumCycles` and `seqNum` are lazy inverses of fact 2: high 16 bits and low 16 bits of the extended value (RtcpReportBlock.kt:70-75).
4. Cumulative lost is read as an unsigned 24-bit value (`get3BytesAsInt` returns `get3Bytes().toPositiveInt()`, jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt:40; used at RtcpReportBlock.kt:125-128). RFC 3550 defines the field as signed 24-bit, so a large negative loss count would read as a huge positive number. Keep this upstream quirk for wire parity; type the Rust field `u32` (see the Rust design note below for the signed-read caveat).
5. Fraction lost is an unsigned byte read as `getByteAsInt` (0..255) (RtcpReportBlock.kt:121).
6. `fromBuffer` builds a fully parsed object; all other field helpers are static buffer accessors (RtcpReportBlock.kt:98-148).
7. No validation: fraction above 255 cannot occur (1 byte), but cumulative lost wider than 24 bits or DLSR wider than 32 bits silently truncates on write (`toInt()` casts, lines 119-148).

## Rust design

`#[derive(Copy, Clone)] pub struct RtcpReportBlock { pub ssrc: u32, pub fraction_lost: u8, pub cumulative_packets_lost: i32, pub extended_highest_seq: u32, pub jitter: u32, pub last_sr: u32, pub delay_since_last_sr: u32 }` with `from_bytes(&[u8]) -> RtcpReportBlock` and `write_to(&self, buf: &mut [u8])`. `Copy` by value removes the upstream lazy fields (fact 3 becomes methods). Keep the exact 3-byte unsigned read and 3-byte write for cumulative lost (fact 4: upstream `toPositiveInt` reads unsigned; declare the field `u32`). The cycles/seq folding constructor (fact 2) has an upstream sign-extension bug: with `cycles > 0` and `seqNum >= 32768` the Short-coerced add corrupts the cycle bits (e.g. cycles=1, seq=0x8000 folds to 0x8000, not 0x18000). Port stance: replicate the arithmetic as-is so generated RRs match upstream byte-for-byte, and record the divergence in a comment. Do not add validation that upstream lacks, except where the Rust type system gets it for free.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): upstream allocates one object per block per SR/RR received and boxed `Long`s per field access on the Kotlin side; the Rust `Copy` struct removes heap use. Copies: 24 bytes into the struct, unavoidable and cheap. No locks, no syscalls. At 10x scale: blocks per compound are at most 31 (builder caps, RtcpSrPacket.kt:210); SR/RR frequency is per endpoint per interval.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `Copy` 24-byte struct instead of heap object with lazy fields | Zero allocation per report block; no lazy-init branches | low | Fixed shape, fixed size; value semantics match the wire exactly |
| Parse SR/RR report blocks directly from the packet buffer inside consumers that need one field | Avoids materializing all blocks when only one SSRC matters | medium | `reportBlocks` parses every block eagerly on first touch (RtcpSrPacket.kt:146-150); consumers often need one block. Keep only if profiling shows it matters |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpReportBlockTest.kt` (96 lines): builder from cycles+seq, buffer parse, and field-level write/read round-trips. Inline byte arrays; no fixture file needed (`fixtures_needed` empty). The SR and RR packet tests already cover blocks inside full packets.

## Open questions

none
