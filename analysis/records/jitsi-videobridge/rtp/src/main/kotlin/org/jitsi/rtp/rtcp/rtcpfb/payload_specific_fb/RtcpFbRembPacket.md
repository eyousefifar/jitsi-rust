---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacket.kt
lang: kt
loc: 186
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-003, R-mx-004]
touchpoints: [RTCP-FB, REMB]
rust_crates: [bytes]
perf_items: 2
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/RtcpFbRembPacketTest.kt"]
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/payload_specific_fb/PayloadSpecificRtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/rtcpfb/RtcpFbPacket.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt]]"
---

## Purpose

REMB (receiver estimated maximum bitrate, draft-alvestrand-rmcat-remb-03) packet: PT 206, FMT 15, a "REMB" magic word, a 6-bit-exponent/18-bit-mantissa bitrate, and a list of SSRCs the estimate applies to (RtcpFbPacket family, docs/02-media-plane.md:68). The bridge parses inbound REMB from senders and builds outbound REMB toward legacy senders.

## In the system

`RembHandler` type-tests `is RtcpFbRembPacket` and forwards only `rembPacket.bitrate.bps` to the transceiver event handler as `bandwidthEstimationChanged`; the `ssrcs` list has no main-tree consumer (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RembHandler.kt:69). `RemoteBandwidthEstimator.createRemb` builds the outbound packet with `RtcpFbRembPacketBuilder(senderSsrc, brBps, ssrcs)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RemoteBandwidthEstimator.kt:130-144). `GoogCcTransportCcEngine` deliberately ignores inbound REMB with a comment about "mysterious spurious REMB" (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcTransportCcEngine.kt:107-113). `RtcpTermination` passes REMB to the listener layer (RtcpTermination.kt:76-80).

## Behavior notes

1. FCI layout: 4-byte "REMB" magic at `FCI_OFFSET`, 1-byte SSRC count, 3-byte BR (6-bit exp then 18-bit mantissa), then count times 4-byte SSRCs (RtcpFbRembPacket.kt:36-55, 80-86).
2. `bitrate` and `numSsrc` are parsed eagerly at construction; `ssrcs` is lazy (RtcpFbRembPacket.kt:62-73). The lazy list allocates per access.
3. Decode: `bitrate = mantissa << exp` (RtcpFbRembPacket.kt:91-103). A mantissa that overflows the shift returns `Long.MAX_VALUE`, interpreted as "unbounded bandwidth", not an error (RtcpFbRembPacket.kt:95-100).
4. Encode: `getExpAndMantissa` shifts right until the mantissa fits 18 bits (RtcpFbRembPacket.kt:108-121). Zero maps to exp 0, mantissa 0 (RtcpFbRembPacket.kt:112).
5. Field writes are bit-level: exp occupies the top 6 bits of the BR byte, mantissa the low 2 bits plus the next 2 bytes (RtcpFbRembPacket.kt:134-144).
6. The builder sets media-source SSRC to 0 and computes the RTCP length from `HEADER_SIZE + 4 + 1 + 3 + 4*ssrcs` (RtcpFbRembPacket.kt:161-184).

## Rust design

`struct RtcpFbRembPacket` view over the buffer with `bitrate()`, `num_ssrc()`, `ssrcs()` as iterators instead of a cached `List<Long>` (removes fact 2's lazy allocation). Encode side: `get_exp_and_mantissa` ported verbatim; keep the `u64::MAX` saturation of fact 3 so a hostile REMB cannot panic. Builder writes into a pooled `BytesMut` sized from the SSRC count. REMB is parse-once-per-report; correctness of the exp/mantissa round trip is the wire-visible contract, gated by the ported test.

## Performance opportunities

Checklist (docs/10-performance-playbook.md#5): one inbound REMB per estimator update and one outbound per RemoteBandwidthEstimator tick. Allocations: the lazy `ssrcs` list per access (RtcpFbRembPacket.kt:69-73); zero after the iterator change. Copies: none. Locks: none. Syscalls: none. At 10x scale: SSRC lists are small (one per sender stream); nothing breaks.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Iterator over SSRCs instead of a lazy cached list | Removes one `List` allocation per REMB handling | low | no main-tree consumer reads the list (RembHandler.kt:69 reads only the bitrate); caching buys nothing (docs/10#5 item 1) |
| Fixed-width bitrate decode without the overflow `shr` check branch ordering change | Negligible; keep the saturation semantics | low | Only accepted as "keep as-is": the Long.MAX_VALUE saturation is wire-visible behavior, not an optimization target |

## Tests and fixtures

Port `RtcpFbRembPacketTest.kt` wholesale; it covers the exp/mantissa round trip, multi-SSRC encode/decode, and overflow saturation. Fixture `rtcp/remb.bin`: one multi-SSRC REMB wire sample.

## Open questions

- Whether the Rust port keeps the legacy REMB send path (RemoteBandwidthEstimator) enabled by default or gates it on the `GoogleCc` engine selection (docs/02-media-plane.md:164). Resolve at `bridge::bwe` wiring.
