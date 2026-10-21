---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSdesPacket.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpSdesPacket.kt
lang: kt
loc: 213
kind: source
priority: 0
target: bridge
subsystem: media.rtcp
status: done
decision: port
risk: medium
requirements: [R-mx-006]
touchpoints: [RTCP SDES]
rust_crates: [bytes]
perf_items: 2
tests_to_port: []
fixtures_needed: ["rtcp/"]
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpHeader.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt]]"
---

## Purpose

Parses the RTCP SDES packet (PT 202, RFC 3550 section 6.5): a list of chunks, each an SSRC/CSRC plus SDES items, terminated by a zero type byte. It models three item kinds: CNAME, unknown (any nonzero type), and the empty terminator. Parse-only; no builder exists.

## In the system

`RtcpPacket.parse` constructs it for type 202 (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtcp/RtcpPacket.kt:90). Inbound, `RtcpTermination` passes it with no special handling (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/RtcpTermination.kt:76-77). The Octo `Relay` reads chunk SSRCs for SSRC tracking (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/relay/Relay.kt:922). No main-tree code reads the CNAME value itself (unverified: grep of jitsi-media-transform and jvb mains finds no CNAME use).

## Behavior notes

1. Chunk walk: start at packet offset+4, parse an `SdesChunk`, advance by its `sizeBytes`, stop when the cursor reaches `length` (RtcpSdesPacket.kt:63-72). The loop compares the absolute cursor against the relative packet length, so a nonzero packet offset truncates the walk; with `offset > 0` and `length <= offset` it yields zero chunks. Real compounds give SDES a nonzero offset whenever it is not first, so this is a live defect, not a style note.
2. Chunk size: `4 + sum(item sizes)` rounded up to a 4-byte boundary with `RtpUtils.getNumPaddingBytes` (RtcpSdesPacket.kt:81-84; RtpUtils.kt:37-41). The terminator byte is counted as a 1-byte item (RtcpSdesPacket.kt:191-193), and chunk padding absorbs the rest.
3. Item walk inside a chunk: parse items until the type byte is 0 (`EmptySdesItem`), advancing by each item's size (RtcpSdesPacket.kt:97-109). No bounds check against the chunk or packet end.
4. Item types: CNAME 1, EMPTY 0, everything else maps to UNKNOWN (RtcpSdesPacket.kt:113-122). Unknown items copy their data bytes and keep size `2 + length` (179-189).
5. CNAME and unknown items both copy their data out of the buffer at parse time (`copyData` allocates from the pool) (RtcpSdesPacket.kt:148-155, 185, 205); the CNAME string is decoded US-ASCII lazily (208-210).
6. `clone` copies the buffer (RtcpSdesPacket.kt:57).

## Rust design

`struct RtcpSdesPacket<'a> { buf: &'a [u8] }` with `chunks() -> impl Iterator<Item = SdesChunk<'a>>`, `SdesChunk { ssrc: u32, items }` borrowing item data as `&[u8]`. Fix fact 1: compute the walk end as `offset + length` so nonzero offsets parse correctly; this changes no valid-wire behavior and repairs relay SSRC tracking. Stop the item walk at the buffer end (fact 3) and return a typed error instead of panicking. CNAME stays a borrowed byte slice with an ASCII decode helper. No builder until a caller needs one (R-mx-002 discipline).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): upstream allocates one list per chunk, one object plus one copied byte array per item, and a String per CNAME touch; frequency is roughly one SDES per compound from browsers. Copies: item data copied at parse (fact 5). No locks, no syscalls. At 10x scale: SDES arrives with every RTCP interval; allocation churn is the only cost.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Borrowed item data instead of `copyData` at parse | Removes one allocation plus copy per SDES item | low | The buffer outlives the parse in the pipeline; copies are pure waste (docs/10#2 S4) |
| Fix the offset walk (fact 1) while porting | Correctness: relay SSRC tracking sees all chunks | low | Absolute-versus-relative comparison is a bug; fixing it cannot break valid streams |

## Tests and fixtures

No dedicated upstream test exists for RtcpSdesPacket (rtp/src/test/kotlin/org/jitsi/rtp/rtcp/ has no SdesPacket test). This is the written reason for the empty `tests_to_port`. Acceptance: add `fixtures/rtcp/` compound bytes containing an SDES chunk with a CNAME and an unknown item, assert chunk SSRC, item types, sizes, and CNAME text; add a nonzero-offset case that pins the fact-1 fix.

## Open questions

- Does any wire peer rely on the bridge forwarding SDES contents (not just SSRCs)? `RtcpTermination` drops SDES from the forwarded set, so the answer appears to be no; confirm against the RtcpTermination record at review.
