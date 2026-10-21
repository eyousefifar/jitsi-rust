---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt
lang: kt
loc: 74
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: [RTCP BYE]
rust_crates: [bytes]
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpByePacketTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
---

## Purpose

Parses the RTCP BYE packet (PT 203, RFC 3550 section 6.6): a list of SSRC/CSRC values leaving the session plus an optional reason string. Parse-only; there is no builder. Fields are lazily parsed once and cached because the packet is treated as immutable (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpByePacket.kt:22-26, 47-67).

## In the system

`RtcpPacket.parse` constructs it for type 203 (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt:84). Inbound, `RtcpTermination` lets it through with no special handling (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:76-77). The Octo `Relay` reads `ssrcs` to track which SSRCs a remote bridge reports as gone (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:924). No main-tree code builds a BYE (unverified: grep of jitsi-media-transform and jvb mains finds no `RtcpByePacketBuilder`).

## Behavior notes

1. `ssrcs` reads `reportCount` entries of 4 bytes each starting at offset+4; the header's RC field is the SC (source count) field for BYE (RtcpByePacket.kt:47-53).
2. `reason` is present only when `8 + (reportCount - 1) * 4 < length`; it reads a 1-byte length then that many bytes (RtcpByePacket.kt:55-67). `8 + (reportCount-1)*4` equals `4 + reportCount*4`, the exact end of the SSRC list — the test pins the boundary at the last SSRC slot, not an off-by-one. The real quirk: a padded no-reason BYE parses its padding as an empty reason string instead of null.
3. The length field covers the reason and any padding; a padded BYE has its padding inside the length (shown by RtcpByePacketTest.kt:48-53 building length `1 + ((1 + reasonSize + 3) / 4)` with `hasPadding = true`).
4. `reason` decodes with the platform charset (`String(buffer, off, len)`), not US-ASCII (RtcpByePacket.kt:62). RFC 3550 says the reason is UTF-8, so this matches in practice.
5. Lazily cached fields stay stale if the buffer changes afterwards; upstream notes this caveat in a TODO (RtcpByePacket.kt:22-26).

## Rust design

`struct RtcpByePacket<'a> { buf: &'a [u8] }` with `ssrcs() -> impl Iterator<Item = u32>` and `reason() -> Option<&[u8]>`, both computed on demand, no caching and no allocation. Port fact 2's exact has-reason test; it is wire-visible. Return the reason as bytes and let callers decode UTF-8, keeping the parser allocation-free. No builder needed until a caller appears (R-mx-002 parse-only discipline).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): upstream allocates two lists (ssrcs, boxed Longs) and a String on first touch; per-BYE frequency is one per endpoint leave. Copies: one String copy for the reason. No locks, no syscalls. At 10x scale BYEs are rare events, so cost is negligible.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Zero-copy `&[u8]` accessors instead of cached lists and String | Removes all allocation per BYE | low | The fields are small, immutable views of the buffer; caching them buys nothing at BYE frequency |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtcp/RtcpByePacketTest.kt` (98 lines): parse a no-reason BYE (ssrcs, null reason, lines 59-65), a padded with-reason BYE (lines 67-73), and serialize round-trips (lines 75-80). Test byte arrays are inline, so no fixture file is needed (`fixtures_needed` empty).

## Open questions

- Whether any code path must generate a BYE in the Rust bridge (for example on endpoint expire toward an Octo relay). Stock-client compatibility needs an answer only if we send one; resolve by grepping relay and endpoint expire records at port time.
