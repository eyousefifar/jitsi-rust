---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt
lang: kt
loc: 119
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt]]"
---

## Purpose

Value type for an amount of data, stored as a bit count. It is the data-volume counterpart of `Bandwidth` and the unit of every size that flows through bandwidth estimation and keyframe budgeting.

## In the system

A plain class holding `var bits: Long` with a private setter (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt:30-35). Users include `KeyframeCost.keyframeSize` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtcp/KeyframeCost.kt:33), the `bandwidthestimation2` stack (`GoogCcNetworkController`, `LossBasedBweV2`, `BitrateProber`, `ProbeController`, and others, verified by grep), `ClassicTransportCcEngine`, and `Bandwidth`'s interop operators (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt:142-156). docs/07-rust-port-architecture.md names no Rust type for it; this record proposes one.

## Behavior notes

1. Internal representation is bits; `bytes`, `kiloBytes`, `megaBytes` are derived doubles (DataSize.kt:34-39).
2. Arithmetic: `+`/`-` exact; `* Int` exact; `* Double` and `/ Double` round to nearest Long; `DataSize / DataSize` yields a `Double` ratio (DataSize.kt:41-51).
3. `toString` picks the largest unit at least 1 among MB, KB, B, then bits, with two decimals (DataSize.kt:53-64).
4. Ordering, equality, and hash derive from `bits` (DataSize.kt:66-79).
5. `toWholeBytes()` rounds to whole bytes and returns a `DataSize` built from the byte count (DataSize.kt:81).
6. Sentinels: `ZERO = 0` and `INFINITY = Long.MAX_VALUE` bits (DataSize.kt:83-86).
7. Extension constructors for `Int` and `Long`: `bits`, `bytes` (multiplies by 8), `kilobytes` (1000 bytes), `megabytes` (1000 kilobytes) — decimal units, not binary (DataSize.kt:89-109).
8. Free functions `max` and `min` (DataSize.kt:111-119).
9. Interop with `Bandwidth` and `Duration` lives in Bandwidth.kt:142-156, not here.

## Rust design

`#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)] pub struct DataSize(pub i64)` next to `Bandwidth` in `bridge::bwe::units`.

- Unlike upstream, which is a mutable class (fact: `var bits` with private setter, DataSize.kt:34-35), the Rust type is an immutable `Copy` newtype. Upstream never mutates an instance after construction (verified by grep of call sites; `unverified` for absolute coverage). This is safe and removes a class of aliasing bugs.
- Implement the operator set of fact 2 with the exact rounding split: `f64` paths round to nearest, integer paths stay exact. Add `Mul<DataSize> for i64`/`f64` to mirror the reversed operators (DataSize.kt:89-91).
- Constructors `DataSize::bits/bytes/kilobytes/megabytes` with the decimal multipliers of fact 7. Add `to_whole_bytes()` returning `DataSize` (fact 5), not an integer, to keep downstream arithmetic in units.
- Keep `ZERO`/`INFINITY` as consts holding `0`/`i64::MAX` (fact 6); `max`/`min` come from `Ord` for free.
- Implement `Display` with the largest-unit rule of fact 3; stats output quotes it.
- The `Bandwidth`/`Duration` interop of Bandwidth.kt:142-156 ports as free functions beside the two types; see the `Bandwidth` record.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): one `i64`, pure arithmetic. Allocations: none. Copies: none. Locks: none. Syscalls: none. At 10x scale nothing grows. No technique from docs/10 sections 2, 3, or 4 applies; "none applies" because the file defines a value type with no data path, state, or I/O.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Pure value type; no per-packet work exists here to remove |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt` (57 loc): units, rounding operators, and `toString`. Add a Rust case asserting decimal (not binary) unit multipliers, since that is the easiest porting mistake. No fixtures.

## Open questions

- none
