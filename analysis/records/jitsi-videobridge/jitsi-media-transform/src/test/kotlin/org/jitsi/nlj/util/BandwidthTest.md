---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt
lang: kt
loc: 119
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: [REMB, transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt]]"
---

## Purpose

Acceptance test for the `Bandwidth` type: unit conversions, arithmetic, Display, comparisons, `per()` construction, interval division, `DataSize` products, and string parsing.

## In the system

Tests `Bandwidth` and its Kotlin operators (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/Bandwidth.kt]]). Pairs with `DataSizeTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt]]).

## Behavior notes

1. Conversions and arithmetic: 2.5 mbps == 2_500_000 bps == 2500 kbps; `*10`, `+500kbps`, `*0.95`, `/4`, and bandwidth/bandwidth division to a plain ratio all hold (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt:29-70).
2. Display picks the largest unit: "2.5 mbps", "500 kbps", and 0.001 mbps prints "1 kbps" (integer bps rounding) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt:71-77).
3. `per()` construction: 1 MB per 1 s is 8 mbps; 2 bits per 5 s truncates to 0 bps; 1 KB per 1 ms is 8 mbps; 6 bits per 1500 ms is 4 bps (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt:86-93).
4. Parsing accepts "10mbps"/"10bps"/"10kbps"/"10 kbps"/"10 KbPs" case-insensitively and throws on an unknown unit ("10foos") (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt:106-117). Division `1.kilobytes / 4.kbps == 2.secs` and `100.kbps * 100.ms == 10000.bits` tie DataSize and Bandwidth (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt:94-105).

## Rust design

Port as `crates/bridge::util::bandwidth::tests`. Decide integer-vs-float bps storage first (the truncation facts pin integer bps); implement `from_str` with the same case-insensitive unit set and error on unknown units.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::bandwidth::tests`. Vectors: the conversion table, the four `per()` results, the five parse strings. No fixtures.

## Open questions

none
