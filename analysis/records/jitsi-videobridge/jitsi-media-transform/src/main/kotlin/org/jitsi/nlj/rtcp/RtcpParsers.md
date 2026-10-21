---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt
lang: kt
loc: 45
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/CompoundRtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
---

## Purpose

Two thin `PacketParser` nodes for the receive pipeline. `CompoundRtcpParser` turns the raw buffer into a `CompoundRtcpPacket` and forces evaluation so parse errors surface in-pipeline. `SingleRtcpParser` parses one non-compound RTCP packet (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RtcpParsers.kt:24-45).

## In the system

`CompoundRtcpParser` sits in the SRTCP receive path after decryption and before `RtcpTermination` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt:266-271). This is step two of the docs/02-media-plane.md:120-122 RTCP inbound path (SRTCP decryption, compound parsing, RTCP termination). The compound splitting and per-subpacket typing live in the rtp crate (`CompoundRtcpPacket.kt`, listed separately in the worklist); this file only wires them as pipeline nodes. `SingleRtcpParser` has no caller in the main tree (unverified: grep of `jitsi-media-transform/src/main` finds only `CompoundRtcpParser` in RtpReceiverImpl.kt:269).

## Behavior notes

1. `CompoundRtcpParser` builds `CompoundRtcpPacket(buffer, offset, length)` from the `PacketInfo` and touches `.packets` to force parsing eagerly, so a malformed packet fails here and the node framework drops it (RtcpParsers.kt:24-35).
2. Compound parsing is fail-closed for the whole datagram: invalid data after a valid sub-packet still drops the entire compound, and unsupported RTCP types parse as `UnsupportedRtcpPacket` instead of failing (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt:61-97).
3. `SingleRtcpParser` calls `RtcpPacket.parse(buffer, offset, length)` (RtcpParsers.kt:37-45).

## Rust design

In the Rust pipeline these nodes disappear into the receive task: after SRTCP decrypt, call `parse_compound_rtcp(&buf[..])?` and drop the datagram on error (fact 1-2 semantics, fail-closed per datagram). The parse result is `Vec<RtcpPacket>` over borrowed views of the pool buffer (docs/10#2 S4): sub-packets reference the datagram, no per-subpacket copy. Eager evaluation needs no special step because Rust parsing is eager. Keep `SingleRtcpParser` only if a single-packet path exists at port time; today it is dead in the main tree (fact in "In the system").

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): upstream parsing re-reads the buffer into typed packet objects but keeps one backing buffer; the forced `.packets` touch (fact 1) is a lazy-list materialization cost per datagram; no locks; no syscalls; at 10x scale this is per-RTCP-datagram work, roughly two orders below the RTP rate.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrowed sub-packet views over the single datagram buffer (no per-subpacket allocation) | Removes one object per RTCP sub-packet | low | Docs/10#2 S4 zero-copy parse discipline; upstream already shares the buffer, the port must not regress it |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtcp/CompoundRtcpParserTest.kt` (116 lines): invalid data at the start and after a valid sub-packet both drop the datagram; unsupported types parse as unsupported rather than error (lines 61-97). Add `fixtures/rtcp/` compound datagrams (SR+RR and a malformed tail) as byte fixtures.

## Open questions

- Whether `SingleRtcpParser` is used outside the main tree (tests, octo/relay). Resolve by grepping the full repo at port time; if unused, do not port it.
