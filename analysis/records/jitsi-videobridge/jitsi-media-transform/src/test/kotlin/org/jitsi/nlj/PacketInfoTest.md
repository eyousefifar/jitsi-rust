---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PacketInfoTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PacketInfoTest.kt
lang: kt
loc: 45
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: [R-mx-006]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt]]"
---

## Purpose

Tests `EventTimeline` (the per-packet debug timeline inside `PacketInfo`): cloning must produce an independent copy, and events added to either copy must not appear in the other.

## In the system

Acceptance check for the `PacketInfo` record's `EventTimeline` design. The timeline exists so `PacketInfo` can carry a debug event trail through the pipeline without extra allocation (jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/PacketInfo.kt).

## Behavior notes

1. A timeline with events A, B clones to an equal-size copy (2 events each) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PacketInfoTest.kt:27-33).
2. Appending "original" to the source grows only the source (3 vs 2) (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PacketInfoTest.kt:35-37).
3. Appending "clone" and "clone2" to the copy grows only the copy (4 vs 3), proving deep-copy independence (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/PacketInfoTest.kt:39-42).

## Rust design

`decision: port`. Target `crates/bridge::pipeline::packet_info::tests` behind the `PacketInfo` port. Upstream clones to detach debug history when a packet is split across handlers; in Rust the same effect is `Clone` on an owned `Vec<Event>` (or an `Arc::make_mut` copy-on-write). The test asserts the independence property; no timing or wire semantics involved.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

Already listed in the source record's `tests_to_port`. Vector extracts: the event sequence A, B, original / clone, clone2 with the expected size pairs (2,2), (3,2), (3,4). No fixtures.

## Open questions

none
