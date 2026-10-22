---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt
lang: kt
loc: 152
kind: test
priority: 2
target: bridge
subsystem: media.allocation
status: done
decision: port
risk: low
requirements: [R-mx-004, R-mx-007]
touchpoints: [VP8, VP9]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpLayerDesc.kt]]"
---

## Purpose

Tests `VpxRtpLayerDesc` index math and smoothed-bitrate state machine: the encoding/tid/sid to flat index mapping for VP8 (simulcast) and VP9 (SVC), plus enable/disable/inherit semantics of the smoothed bitrate tracker.

## In the system

Acceptance check for the `RtpLayerDesc` record. The index constants feed layer selection and projection; the smoothed-bitrate state feeds allocator stability (R-mx-004) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt:24-26).

## Behavior notes

1. VP8 layer index is `encodingIndex*64 + tid` (indices 0,1,2,64,65,66,128,129,130) while `layerId` stays the tid (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt:28-58).
2. VP9 layer index is `sid*8 + tid` (indices 0..2, 8..10, 16..18) and `layerId` equals that same full index (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt:63-93).
3. Smoothed bitrate falls back to the short-window rate until enabled and until its 5-second window fills; at nowMs=6000 with one update it is strictly lower than the short-window rate (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt:96-119).
4. Re-enabling preserves collected history, disabling reverts to the short-window rate, and `inheritFrom` carries an established tracker to the replacement layer (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/RtpLayerDescTest.kt:121-151).

## Rust design

`decision: port`. Target `crates/bridge::media::layer_desc::tests` behind the `RtpLayerDesc` port. Facts 1-2 pin the packed index bit layout as const functions; facts 3-4 pin the `SmoothedState` lifecycle (idle, filling, active, disabled, inherited). Keep the 5 s default window and the update-then-query offsets (+100 ms) exactly.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the source record's `tests_to_port`. Vector extracts: the full 9-entry VP8 and VP9 index/layerId tables (lines 40-58, 75-93), the 1000-byte update at t=6000 with +100 ms queries, and the enable/disable/inherit sequence. No fixtures.

## Open questions

none
