---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackControllerTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackControllerTest.kt
lang: kt
loc: 78
kind: test
priority: 2
target: bridge
subsystem: media.bwe
status: done
decision: port
risk: low
requirements: [R-mx-003, R-mx-004]
touchpoints: [transport-cc]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackController.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/GoogCcNetworkController.kt]]"
---

## Purpose

Unit tests of `CongestionWindowPushbackController`. Port of WebRTC `congestion_window_pushback_controller_unittest.cc` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/rtp/bandwidthestimation2/CongestionWindowPushbackControllerTest.kt:21-26). Field-trial-dependent WebRTC tests are skipped (CongestionWindowPushbackControllerTest.kt:76).

## In the system

Acceptance check named in the CongestionWindowPushbackController.kt record's `tests_to_port`. Four tests cover the whole non-trial surface: each sets outstanding data and a data window, then asserts the returned target bitrate.

## Behavior notes

1. With 100000 bytes outstanding and a 50000-byte window, 80000 bps backs off to 72000, and a second update compounds to `(72000 * 0.9 * 0.9).toInt()` (CongestionWindowPushbackControllerTest.kt:29-41).
2. Outstanding data just under the window (199999 vs 200000) leaves 80000 bps unchanged (CongestionWindowPushbackControllerTest.kt:43-51).
3. At 35000 bps a full window applies one 0.9 step, then a 20000-byte window floors the rate at exactly 30000 bps (CongestionWindowPushbackControllerTest.kt:53-65).
4. An unset data window means no pushback even with 1e8 bytes outstanding (CongestionWindowPushbackControllerTest.kt:67-74).

## Rust design

Port as `crates/bridge::bwe::congestion_window_pushback_controller::tests`. Straight unit tests over the ported struct; the Kotlin integer-truncation expectations (`.toInt()`) fix the Rust arithmetic as `f64` multiply then `as i64` truncation. Keep that exactness — the truncated values are the pinned contract.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/bridge::bwe::congestion_window_pushback_controller::tests`. Vectors to keep: (outstanding, window, input bps, expected bps) rows — (100000, 50000, 80000, 72000), then 58320; (199999, 200000, 80000, 80000); (100000, 50000, 35000, 31500) then 30000 floor; (1e8, unset, 80000, 80000). No fixtures.

## Open questions

none
