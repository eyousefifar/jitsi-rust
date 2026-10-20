---
id: jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt
lang: kt
loc: 178
kind: source
priority: 0
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: [REMB, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: ["jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/BitrateTracker.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation/BandwidthEstimatorConfig.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/ClassicTransportCcEngine.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi_modified/impl/neomedia/rtp/sendsidebandwidthestimation/config/SendSideBandwidthEstimationConfig.kt]]"
---

## Purpose

Value type for a bit rate in bits per second. It gives bandwidth arithmetic unit safety and fixed formatting. The whole bandwidth-estimation and allocation stack speaks this type.

## In the system

`@JvmInline value class Bandwidth(val bps: Long)` wraps a single Long (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt:28-29). Bandwidth estimators and engines exchange it: `TransportCcEngine.BandwidthListener.bandwidthEstimationChanged(newValue: Bandwidth)` (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/TransportCcEngine.kt:80-81), and the `Transceiver` wires such a listener to the sender (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/Transceiver.kt:149-151). Grep finds more than 30 using files across `nlj/rtp`, `bandwidthestimation`, and `bandwidthestimation2`. docs/07-rust-port-architecture.md names no Rust type for it; this record proposes one (see Rust design).

## Behavior notes

1. Derived units are computed doubles: `bytesPerSec = bps / 8`, `kbps = bps / 1000`, `mbps = bps / 1e6` (Bandwidth.kt:32-37).
2. Arithmetic: `+`/`-` are exact on bps; `* Double` rounds to nearest Long; `* Int` is exact; `/ Double` rounds; `/ Int` truncates; `Bandwidth / Bandwidth` yields a plain `Double` ratio (Bandwidth.kt:39-65).
3. Ordering compares `bps` (Bandwidth.kt:67). Equality comes from the value class, so it is bps equality. `unverified`: no explicit `equals` override exists; this is Kotlin value-class semantics.
4. `toString` picks the largest unit whose value is at least 1 and prints two decimals (Bandwidth.kt:69-79).
5. Infinities are sentinel values `INFINITY = Bandwidth(Long.MAX_VALUE)` and `MINUS_INFINITY = Bandwidth(Long.MIN_VALUE)`; `isInfinite` tests only these two; `ZERO` is 0 bps (Bandwidth.kt:81-83, 97-99).
6. `fromString` splits digits from non-digits, then accepts units `bps`, `kbps`, `mbps` case-insensitively; anything else throws `IllegalArgumentException` (Bandwidth.kt:86-95).
7. Extension constructors exist for `Int`, `Float`, `Double`, `Long` in `bps`, `bytesPerSec` (multiplies by 8), `kbps`, `mbps` (Bandwidth.kt:103-140).
8. Interop with `DataSize`: `DataSize.per(Duration)` = `bits * 1_000_000 / micros`; `DataSize / Bandwidth` = a `Duration` in rounded nanoseconds; `Bandwidth * Duration` = a `DataSize` in rounded bits (Bandwidth.kt:142-156).
9. `Iterable<Bandwidth>.sum()` uses `reduce`, so it throws on an empty collection (Bandwidth.kt:159-161). Free functions `max`, `min`, and `coerceAtMost` complete the API (Bandwidth.kt:166-178).

## Rust design

`#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)] pub struct Bandwidth(pub i64)` in the `bridge` crate, re-exported from a small `bridge::bwe::units` module next to `DataSize`. docs/07 section 3 names no crate for this; no external dependency is needed.

- Implement `Add/Sub/Mul<i64>/Mul<f64>/Div` with the exact rounding split from fact 2: `f64` paths round to nearest, integer paths stay exact or truncate. The rounding mode is observable in estimator behavior, so port it, do not "simplify" it.
- Represent `INFINITY`/`MINUS_INFINITY` as `Bandwidth::INFINITY`/`MINUS_INFINITY` consts holding `i64::MAX`/`i64::MIN`, plus `is_infinite()` checking exactly those two, mirroring fact 5. Keep them as values, not `Option`s, so allocator math (`min`, `coerce_at_most`) ports unchanged.
- Replace the unit suffix extensions with constructors: `Bandwidth::bps(i64)`, `from_kbps`, `from_mbps`, `from_bytes_per_sec`. A `bytes_per_sec` constructor must multiply by 8 exactly like fact 7.
- Implement `Display` with the largest-unit rule from fact 4. Stats and logs quote this string, so the format is observable output.
- `from_string` returns `Result<Bandwidth, ParseError>`; keep the accepted unit set of fact 6. It parses config strings, so failure must be a typed error, not an exception.
- `sum` becomes `impl Iterator<Item = Bandwidth> -> Option<Bandwidth>` (fold), removing the empty-collection exception.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5): this type is one `i64` of data with pure arithmetic. Allocations: none (Copy). Copies: none. Locks: none. Syscalls: none. At 10x scale nothing grows. No technique from docs/10 section 2, 3, or 4 applies; "none applies" because the file defines a value type with no data path, I/O, or state.

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Pure value type; no per-packet work exists here to remove |

## Tests and fixtures

Port `jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt` (119 loc): units, arithmetic rounding, `toString` formatting, and `fromString` parsing. Add one Rust case for the sentinel infinities and `sum` on an empty iterator, which upstream leaves to exception semantics (fact 9). No fixtures.

## Open questions

- Whether any config path feeds `fromString` with decimal amounts like `"2.5mbps"` is `unverified`; the digit/non-digit split parses the digits as an integer (Bandwidth.kt:87-89), which would drop the fraction. Resolve by grepping config defaults in `jvb` during the M3 config port.
