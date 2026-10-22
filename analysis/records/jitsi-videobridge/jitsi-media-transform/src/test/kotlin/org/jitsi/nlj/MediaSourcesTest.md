---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt
lang: kt
loc: 94
kind: test
priority: 2
target: bridge
subsystem: media.allocation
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
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSources.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/MediaSourceDesc.kt]]"
---

## Purpose

Tests the `MediaSources.setMediaSources` change-signaling contract: when a re-signaled source list counts as "changed" and when equal sources must keep the previously stored objects.

## In the system

Acceptance check for the `MediaSources` record. Sources are built with one `RtpEncodingDesc` per SSRC (`createSource(1000)`, `createSource(2000, 2001)`), so equality is by SSRC sets (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt:27-31,88-93).

## Behavior notes

1. The first `setMediaSources` signals a change and stores the given objects in order (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt:33-40).
2. Re-setting the same objects, or equal-but-distinct objects, signals no change and keeps the originally stored instances (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt:42-58).
3. Adding a source, removing a source, or both at once each signals a change while keeping every old object that is still present (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/MediaSourcesTest.kt:60-85).

## Rust design

`decision: port`. Target `crates/bridge::media::sources::tests` behind the `MediaSources` port. Fact 2 is the semantic anchor: equality by content, and stored objects must survive re-signaling so measured layer statistics are not reset. In Rust this falls out of the two-phase merge keeping old `Arc<MediaSourceDesc>` values; the test asserts identity via pointer or a generation counter.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the source record's `tests_to_port`. Vector extracts: the six-step set sequence A,B -> A,B -> A',B' -> A',B',C -> A -> A',C with expected `changed` flags true,false,false,true,true,true. No fixtures.

## Open questions

none
