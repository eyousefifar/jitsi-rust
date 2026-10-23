---
id: jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/unsigned/Unsigned.kt
repo: jitsi-videobridge
path: rtp/src/main/kotlin/org/jitsi/rtp/extensions/unsigned/Unsigned.kt
lang: kt
loc: 52
kind: source
priority: 0
target: bridge
subsystem: media.util
status: done
decision: drop
risk: low
requirements: [R-mx-002]
touchpoints: [RTP, RTCP]
rust_crates: []
perf_items: 0
tests_to_port: ["rtp/src/test/kotlin/org/jitsi/rtp/extensions/unsigned/UnsignedKtTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/extensions/bytearray/ByteArrayExtensions.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/rtp/RtpHeader.kt]]"
  - "[[jitsi-videobridge:rtp/src/main/kotlin/org/jitsi/rtp/util/FieldParsers.kt]]"
---
## Purpose

Widening conversions that keep unsigned values unsigned: `Byte.toPositiveInt`, `Short.toPositiveInt`, `Int.toPositiveLong`, plus looser `Number` variants. Kotlin (on the JVM) lacks usable unsigned types here, so wire fields wider than their signed container are stored sign-clean with these masks.

## In the system

The most used helper file in the rtp library by call count: grep at analysis time finds roughly 58 uses of `toPositiveInt` and 21 of `toPositiveLong` across the rtp and transceiver modules. Representative: `RtpHeader` masks a 7-bit field then widens (RtpHeader.kt:98), `FieldParsers` widens every parsed field (FieldParsers.kt:31, 40), and TWCC feedback widens deltas (RtcpFbTccPacket.kt:496).

## Behavior notes

1. `toPositiveInt` on `Byte` is `toInt() and 0xFF`; on `Short` it is `and 0xFFFF`; `Int.toPositiveLong` is `and 0xFFFFFFFF` (Unsigned.kt:32-34). Each strips the sign extension a JVM widening would add.
2. The `Number` overloads (Unsigned.kt:37-52) dispatch at runtime on the boxed type and produce the same masks.
3. The class comment states the design rule: unsigned fields are held in a larger signed type, and the reverse narrowing needs no helper (Unsigned.kt:21-31).
4. Upstream test `rtp/src/test/kotlin/org/jitsi/rtp/extensions/unsigned/UnsignedKtTest.kt` pins the masks.

## Rust design

Drop; do not port. Reason: Rust has native `u8`/`u16`/`u32`/`u64`, so the entire file expresses a JVM limitation, not a behavior. The ported parsers store wire fields in unsigned types directly and the conversions vanish. Two semantic rules must survive in every ported parser: (a) fields shorter than their container keep their value exactly (`0xFF` stays 255, never -1) — in Rust this is automatic; (b) upstream's occasional signed interpretations of wire fields (for example cumulative-lost in RTCP is signed 24-bit) must be modeled with explicit signed types at those parse sites, not by porting these masks. Mask combinations such as `(buf[i].toInt() and 0x7F).toPositiveInt()` (RtpHeader.kt:98) translate to a plain `u8` mask read.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): the helpers are single AND instructions; allocations, copies, locks, syscalls are zero; nothing scales. Technique: none applies.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | — | — | Native unsigned types make the conversion a compile-time non-event |

## Tests and fixtures

No port. The mask semantics are absorbed into the parser tests (RTCP, TWCC, RTP header) that already pin every field value on real packets. No fixture.

## Open questions

none.
