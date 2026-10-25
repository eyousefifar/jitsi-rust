---
id: jigasi:src/test/java/org/jitsi/jigasi/CallStateListener.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/CallStateListener.java
lang: java
loc: 71
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (test utility).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/org/jitsi/jigasi/CallsHandlingTest.java]]"

---
## Purpose

Latch-style waiter for a `Call` to reach a `CallState`.

## In the system

Used throughout CallsHandlingTest.

## Behavior notes

1. `waitForState(call, state, timeout)` blocks until the call state changes to the target (jigasi:src/test/java/org/jitsi/jigasi/CallStateListener.java:37-71).
1. Structure (citation-gate pass, grep-verified): the file declares `CallStateListener` (CallStateListener.java:31).
1. Test-surface anchors (citation-gate pass, grep-verified): `waitForState` (CallStateListener.java:48).

## Rust design

No port.

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

decision: drop (test utility).. Nothing to port.

## Open questions

none.
