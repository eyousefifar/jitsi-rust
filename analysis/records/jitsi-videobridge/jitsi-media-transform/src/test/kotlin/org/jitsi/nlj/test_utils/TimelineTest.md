---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/TimelineTest.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/TimelineTest.kt
lang: kt
loc: 43
kind: test
priority: 2
target: bridge
subsystem: test.infra
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt]]"
---

## Purpose

A tiny DSL that records clock operations (`time`, `run`, `elapse`) in a list and replays them in order via `.run()`. It makes scripted fake-clock tests readable.

## In the system

Defined in the same test file it serves: class `TimelineTest` plus top-level `timeline(clock) { ... }` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/TimelineTest.kt:23-43). Consumers: `EndpointConnectionStatsTest` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/stats/EndpointConnectionStatsTest.kt]]) and `RtpPacketGenerator` (see [[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/RtpPacketGenerator.kt]]).

## Behavior notes

1. Operations are queued, not executed: `time(ms)`, `run(block)`, and `elapse(duration)` only append closures (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/TimelineTest.kt:26-36).
2. `run()` invokes every queued task in insertion order (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/test_utils/TimelineTest.kt:38-40).

## Rust design

Port as a Rust test helper `Timeline` over the crate's `Clock` trait: `Vec<Box<dyn FnOnce()>>` queue with `time`, `run`, `elapse`, `execute`. In Rust the closure-recording DSL is often unnecessary; the port may keep only the ordering guarantee and let tests call clock methods directly. Keep it because estimator tests read as timelines.

## Performance opportunities

none applies — test-only code, never on a data path.

## Tests and fixtures

`tests_to_port` is empty: the file is its own trivial test; acceptance is that the ported `EndpointConnectionStatsTest` and `RtpPacketGenerator` compile and pass against it. No fixtures.

## Open questions

none
