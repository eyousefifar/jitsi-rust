---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt
lang: kt
loc: 182
kind: source
priority: 0
target: bridge
subsystem: media.rtp
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-006]
touchpoints: [RTP, RTCP, transport-cc]
rust_crates: []
perf_items: 1
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/util/RtpUtilsTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumber.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/GenericAdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionContext.java]]"
  - "[[jitsi-videobridge:jvb/src/main/java/org/jitsi/videobridge/cc/vp8/VP8Frame.java]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt]]"
---

## Purpose

Static arithmetic for RTP sequence numbers and timestamps: wraparound-correct deltas, serial-order comparisons, RTCP length and padding math, an in-between sequence iterator, and RTP-timestamp-to-wall-clock conversion. Every per-packet ordering decision in the bridge goes through these functions.

## In the system

A grep finds `RtpUtils.` in 35 files. The typed wrapper `RtpSequenceNumber` delegates its comparisons here (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpSequenceNumber.md, In the system). The codec projection layer uses the comparisons per accepted or dropped frame: `GenericAdaptiveSourceProjectionContext`, `VP8AdaptiveSourceProjectionContext`, `VP8Frame` (all linked; see also the projection records' links lists, which already point back at this file). `RetransmissionRequester` walks gaps with `isNextAfter` and `sequenceNumbersBetween` to build NACKs (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/RetransmissionRequester.kt:117, 126). `IncomingStatisticsTracker` converts RTP timestamps to instants for jitter and received-stats (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/transform/node/incoming/IncomingStatisticsTracker.kt:27, 59). `SsrcCache` uses the comparisons for SSRC ordering (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/SsrcCache.kt). All functions are pure statics; call sites run on per-endpoint ordered tasks (R-mx-006), so there is no shared mutable state to guard.

## Behavior notes

1. `calculateRtcpLengthFieldValue(sizeBytes)` returns `(sizeBytes / 4) - 1` and throws a bare `Exception` when `sizeBytes` is not a multiple of 4; the contract requires the size to include padding (jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/RtpUtils.kt:24-33).
2. `getNumPaddingBytes` returns 0 to 3, the bytes needed to pad to a 4-byte word boundary (RtpUtils.kt:37-43).
3. `getSequenceNumberDelta(a, b)` computes `(a - b)` coerced to `Short`, which folds the difference into the range -32768..32767: the shortest signed delta mod 2^16 (RtpUtils.kt:53-65). `getSequenceNumberDelta(1, 65530) == 7` (pinned in RtpUtilsTest.kt:33).
4. `applySequenceNumberDelta(start, delta)` masks with `0xffff` (RtpUtils.kt:75); `applyTimestampDelta` masks with `0xffff_ffffL` (RtpUtils.kt:85). Wraparound is the mask, not a branch.
5. `isNewerSequenceNumberThan`/`isOlderSequenceNumberThan` are sign tests on the delta (RtpUtils.kt:88-91); the same pattern for timestamps uses `getTimestampDiffAsInt`, `(a - b).toInt()`, folding into -2^31..2^31-1 (RtpUtils.kt:94-97, 104-112). Exactly half the circle is "newer"; a delta of 0 is neither.
6. `sequenceNumbersBetween(older, newer)` is a lazy `generateSequence` from `older` (exclusive) to `newer` (exclusive), stepping with `% 0x1_0000`, so it wraps (RtpUtils.kt:118-128; rollover case pinned in RtpUtilsTest.kt:114-117).
7. `millisToNtpTimestamp` delegates to `org.jitsi.utils.TimeUtils.toNtpTime` (RtpUtils.kt:136). The jitsi-utils implementation is outside `reference/` and stays `unverified`.
8. `convertRtpTimestampToMs` does floating-point division by `ticksPerSecond` and scales to milliseconds (RtpUtils.kt:139-141); `convertRtpTimestampToInstant` builds an epoch-relative `Instant` (RtpUtils.kt:143-144). The incoming-stats path uses the Instant form (IncomingStatisticsTracker.kt:59).
9. Infix helpers on `Int`/`Long`: `isNewerThan`, `isOlderThan`, `isNewerTimestampThan`, `isOlderTimestampThan` (RtpUtils.kt:148-161); `rolledOverTo` is true when the serial order says older and the raw value is smaller (RtpUtils.kt:166-170); `isNextAfter` is delta == 1 across wraparound (RtpUtilsTest.kt:98-107 pins `0 isNextAfter 65535`); `numPacketsTo` is `-delta - 1` and its comment admits the older-than precondition is unenforced (RtpUtils.kt:179-182).

## Rust design

Free functions in the shared media-util module, exact over the wire-sized types:

- `pub fn seq_delta(a: u16, b: u16) -> i16 { a.wrapping_sub(b) as i16 }` and `pub fn apply_seq_delta(start: u16, delta: i16) -> u16 { start.wrapping_add(delta as u16) }`. The Kotlin `Int` parameters exist because JVM headers parse into `Int`; the Rust port narrows to `u16` at the parse boundary so the coercion trick becomes `wrapping_sub` (fact 3).
- `pub fn ts_delta(a: u32, b: u32) -> i32 { a.wrapping_sub(b) as i32 }` and `apply_ts_delta` with `wrapping_add` (facts 4-5). Keep 32-bit types exact; widening to 64-bit would change the wrap point.
- `pub fn seqs_between(older: u16, newer: u16) -> impl Iterator<Item = u16>`: a wrapping increment iterator, exclusive on both ends, allocation-free (fact 6). Kotlin's lazy `Sequence` becomes a struct with `Iterator`; no behavior change.
- `rtcp_length_field(size: usize) -> Result<u16, RtcpLengthError>` replaces the bare `Exception` of fact 1 with a typed error; `padding_to_word(size: usize) -> usize` ports fact 2.
- `rolled_over_to`, `is_next_after`, `num_packets_to` port as `u16` methods or free functions; `num_packets_to` keeps the precondition documented and returns the same value (fact 9).
- The timestamp-to-wall-clock pair needs `TimeUtils.toNtpTime` semantics from fact 7, which are `unverified`; port it as its own small function with an NTP-format test and leave `convertRtpTimestampToMs`'s float division as written (fact 8) to keep numeric output identical.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations per packet: zero. The lazy `Sequence` allocates one iterator object in Kotlin; the Rust iterator is a stack value (fact 6).
2. Copies: none; everything is scalar arithmetic.
3. Locks: none. 4. Syscalls: none.
5. At 10x scale: these functions run several times per forwarded packet (discarder ordering, projection, NACK gap walks, stats). Cost is a subtract and a compare each; nothing breaks first.
6. Applied technique: none of S1-S9 applies. This is pure arithmetic; the only job is to keep it inlined (checklist item 1, zero abstraction cost).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| `#[inline]` free functions on `u16`/`u32` instead of a companion-object dispatch through boxed `Int` parameters | Zero-cost abstraction; per-packet compare path stays a subtract and a compare | low | Same semantics with no JVM autoboxing layer (docs/10#5 item 1); RtpUtilsTest pins every wraparound edge |

## Tests and fixtures

Port `rtp/src/test/kotlin/org/jitsi/rtp/util/RtpUtilsTest.kt` wholesale: delta and apply-delta tables including both wraparound directions (RtpUtilsTest.kt:28-53), newer/older comparisons (54-64, 78-88), timestamp delta wraparound at `0xffff_fff0` (65-76), `rolledOverTo` both ways (89-97), `isNextAfter` edges (98-108), and `sequenceNumbersBetween` with rollover (109-118). Add one test for `calculateRtcpLengthFieldValue`'s error path, which upstream leaves untested here. Pure logic; no fixture needed (`fixtures_needed` empty).

## Open questions

1. `TimeUtils.toNtpTime` (fact 7) lives in the jitsi-utils dependency, outside `reference/`. Resolve by obtaining that source or by testing against known NTP timestamp vectors; the port needs its exact 2^32 scaling of milliseconds.
2. `numPacketsTo`'s unenforced precondition (fact 9) can hide caller misuse. Resolve by grepping its call sites when porting; either assert the precondition or document the wrap value each caller tolerates.
