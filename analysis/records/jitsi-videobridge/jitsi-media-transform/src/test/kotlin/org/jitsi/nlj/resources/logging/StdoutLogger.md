---
id: jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/logging/StdoutLogger.kt
repo: jitsi-videobridge
path: jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/logging/StdoutLogger.kt
lang: kt
loc: 143
kind: test
priority: 2
target: bridge
subsystem: media.pipeline
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jitsi-media-transform/src/main/kotlin/org/jitsi/nlj/RtpReceiverImpl.kt]]"
  - "[[jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/module_tests/ReceiverFactory.kt]]"
---

## Purpose

Test replacement for the `org.jitsi.utils.logging2.Logger` interface: prints to stdout behind a level gate so harness and Kotest runs stay quiet by default but can be made verbose.

## In the system

Default `Logger` of the factories and of most nlj Kotest specs (`StdoutLogger()` with level OFF).

## Behavior notes

1. Default level is OFF, so construction alone silences everything (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/logging/StdoutLogger.kt:26-35).
2. A child logger copies the parent's level at creation time; later parent changes do not propagate (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/logging/StdoutLogger.kt:28-29,37-39).
3. Logging gates on integer level comparison, then prints `name: context msg` (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/logging/StdoutLogger.kt:53-59).
4. Handler methods are explicit stubs (jitsi-videobridge:jitsi-media-transform/src/test/kotlin/org/jitsi/nlj/resources/logging/StdoutLogger.kt:139-142).

## Rust design

Do not port the class; port the role. Rust logging uses `tracing` with a `tracing-test`/`builder(noop)` subscriber whose filter level the harness sets. Requirements list is empty: pure logging infra, no media requirement touches it. Safe: zero wire impact.

## Performance opportunities

none applies — test logging.

## Tests and fixtures

`tests_to_port` is empty: this record is the upstream artifact; nothing to assert beyond compile-time trait fit. Port target: `crates/bridge::nlj::test_support` logging setup.

## Open questions

none
