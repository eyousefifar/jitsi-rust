---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumber.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumber.kt
lang: kt
loc: 114
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, transport-cc]
rust_crates: []
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumberTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt]]"
---

## Purpose

A 16-bit RTP sequence number with wraparound-correct arithmetic, as a Kotlin inline (value) class. It stores the raw `Int` coerced to 0..65535 and delegates comparison to the serial-number delta. The file also provides a wraparound-correct range/progression type.

## In the system

Arithmetic comes from `RtpUtils.getSequenceNumberDelta`, which coerces the difference to a `Short`, giving the shortest signed delta mod 2^16 (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt:54-65). Production users: `TransportFeedbackAdapter` (transport-cc feedback construction) converts packet sequence numbers to build received-packet lists (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/TransportFeedbackAdapter.kt), and `RedPacketParser` synthesizes redundancy sequence numbers with `toRtpSequenceNumber` (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RedPacketParser.kt:94-95). Elsewhere the codebase mostly uses the raw-`Int` `isNewerThan`/`isNextAfter` infix helpers from RtpUtils.kt:155-182, so this class is the typed edge, not the only comparison path.

## Behavior notes

1. `Int.toRtpSequenceNumber()` masks with 0xffff, so any int coerces into the 16-bit domain (RtpSequenceNumber.kt:63).
2. `plus`/`minus` add and re-coerce; wraparound is free because of the mask (RtpSequenceNumber.kt:48-52).
3. `compareTo` returns the signed delta, so ordering is the RFC 1982-style serial comparison: 65534 < 0, 32768 < 0, 32767 > 0 (RtpSequenceNumber.kt:54; asserted in RtpSequenceNumberTest.kt:58-70).
4. `INVALID` is the raw value -1, which coerces to 65535 when masked; it is a sentinel, not a special case (RtpSequenceNumber.kt:58-60).
5. `inc`/`dec` operators are deliberately NOT implemented: the upstream comment shows they produced inconsistent results between direct and boxed value-class use (RtpSequenceNumber.kt:31-46). Only `+=`/`-=` (plus/minus) are safe.
6. `RtpSequenceNumberProgression` iterates a closed range across wraparound, stepping by any int; `downTo` steps -1 (RtpSequenceNumber.kt:56, 69-114). The iterator compares with the serial order, not integer order (RtpSequenceNumber.kt:94).
7. The progression avoids `ClosedRange` inheritance on purpose, because inline-class boxing breaks it (upstream comment citing JetBrains YouTrack KT-30716, RtpSequenceNumber.kt:66-68).

## Rust design

`#[derive(Clone, Copy, PartialEq, Eq)] struct RtpSeq(u16)` with `fn delta(self, other: Self) -> i16 { self.0.wrapping_sub(other.0) as i16 }`, `Add`/`Sub` by wrapping add, and `Ord` NOT derived — implement `partial_cmp` over the i16 delta as `impl` of a custom `seq_cmp`, because derived `Ord` would be plain integer order and silently wrong. Provide `RtpSeqRange { start, end, step }` with an `Iterator` porting facts 6-7; `u16` never boxes, so the Kotlin inline-class pitfalls (fact 5) disappear, but keep the same operator surface to keep ported tests literal. Port `INVALID` as `Option<RtpSeq>` at call sites instead of a 65535 sentinel, where the consumer can express absence (the sentinel collides with a legal number 65535; note this in the port review).

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: none; value class compiles to an Int (fact 7 notes the boxing caveat). Rust `u16` newtype is a register value.
2. Copies: none. 3. Locks: none. 4. Syscalls: none.
5. At 10x scale: this runs per packet in TCC feedback construction; cost is one subtract. Nothing breaks first.
6. Technique: none applies (pure arithmetic).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Make `delta` a `#[inline]` free function on `u16` and keep the newtype only at API boundaries | Zero-cost arithmetic identical to raw ints, with type safety at boundaries | low | The class exists for type safety, not computation; docs/10#5 item 1 (no allocation, no abstraction cost) |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumberTest.kt` (rollover both directions, comparison edges at 32767/32768, rangeTo across wraparound, downTo). Pure logic; no fixture needed (`fixtures_needed` empty).

## Open questions

- none
