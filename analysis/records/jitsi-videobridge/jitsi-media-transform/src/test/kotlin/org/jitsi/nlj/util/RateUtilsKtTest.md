---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RateUtilsKtTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RateUtilsKtTest.kt
lang: kt
loc: 43
kind: test
priority: 2
target: bridge
subsystem: media.util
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt]]"
---
## Purpose

Tests the `RateUtils` extensions: `size atRate bandwidth == duration` and `howMuchCanISendAtRate(bandwidth).in(duration) == size`.

## In the system

Tests `RateUtils.kt` (see [[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/util/RateUtils.kt]]). These helpers parameterize `RtpPacketGenerator`'s bitrate mode (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt]]).

## Behavior notes

1. `1.megabytes atRate 1.mbps == 8.secs` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RateUtilsKtTest.kt:27-30).
2. `howMuchCanISendAtRate(1.mbps).in(8.secs) == 1.megabytes`, and the fractional case `.in(800.ms) == 100.kilobytes` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/util/RateUtilsKtTest.kt:32-41).
1. Structure (citation-gate pass, grep-verified): the file declares `RateUtilsKtTest` (RateUtilsKtTest.kt:23).

## Rust design

Port as `crates/bridge::util::rate_utils::tests`: two functions `duration_for_size_at_rate(size, rate)` and `size_sent_at_rate_for(rate, duration)` with these three vectors. They must be exact inverses — assert the round trip too.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::util::rate_utils::tests`. Vectors: `(1 MB, 1 mbps, 8 s)` and `(1 mbps, 800 ms, 100 KB)`. No fixtures.

## Open questions

none
