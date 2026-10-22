---
id: jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/Util.java
repo: jitsi-videobridge
path: jvb/src/test/java/org/jitsi/videobridge/Util.java
lang: java
loc: 97
kind: test
priority: 2
target: bridge
subsystem: shared.testing
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: [parking_lot]
perf_items: 0
tests_to_port: ["jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/Util.java"]
fixtures_needed: []
links:
  - "[[jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/cc/vp8/VP8AdaptiveSourceProjectionTest.java]]"
---

## Purpose

Static test helpers: exception-free sleep, poll-until-equals (`waitForEquals`), and timeout handling for tests that wait on background threads.

## In the system

Used by the Java-side tests (e.g. VP8 projection tests) that wait for asynchronous rewrites. Not a test itself; it is harness code.

## Behavior notes

1. `sleepNoExceptions(millis)` swallows `InterruptedException` and keeps sleeping the remainder (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/Util.java:33-40).
2. `waitForEquals(message, expected, supplier, timeout)` polls the supplier until it equals expected or the timeout elapses, then asserts with the message (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/Util.java:56-77).
3. The overload set allows supplying a custom poll interval; JUnit's `assertEquals` is the final assertion primitive (jitsi-videobridge:jvb/src/test/java/org/jitsi/videobridge/Util.java:20,73-97).

## Rust design

Port as `crates/bridge/tests/common/util.rs`: `wait_for_equals(closure, expected, timeout)` using `tokio::time::sleep` and `assert_eq!`. No thread-interrupt semantics needed.

## Performance opportunities

none applies — polling helper for tests only.

## Tests and fixtures

Ported as scaffolding consumed by the other Java-suite ports.

## Open questions

none
