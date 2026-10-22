---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt
lang: kt
loc: 57
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-004]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt]]"
---

## Purpose

Acceptance test for the `DataSize` type: unit equivalence, arithmetic, and human-readable Display.

## In the system

Tests `DataSize` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/DataSize.kt]]). Pairs with `BandwidthTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/BandwidthTest.kt]]).

## Behavior notes

1. Equivalence and arithmetic: 1000 bytes == 1 KB, 1 MB == 8_000_000 bits, `+`/`-`/`*10` behave (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt:26-38).
2. Display rules: 8_000_000 bits -> "1 MB", 1000 bytes -> "1 KB", 1551 bytes -> "1.55 KB", 1551 KB -> "1.55 MB", 32 bits -> "4 B", 36 bits -> "4.5 B", 4 bits -> "4 bits" — the unit ladder is bits/B/KB/MB with sub-byte fallback to bits (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt:39-49).
3. Ordering: 2 MB > 1 MB, 1000 bits > 999 bits (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/DataSizeTest.kt:50-56).

## Rust design

Port as `crates/bridge::util::data_size::tests`. Port the Display ladder exactly (it feeds logs and stats output that humans diff against upstream). The 36 bits -> "4.5 B" fact pins fractional bytes with one decimal.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::data_size::tests`. Vectors: the seven Display strings and the equivalence tuples. No fixtures.

## Open questions

none
