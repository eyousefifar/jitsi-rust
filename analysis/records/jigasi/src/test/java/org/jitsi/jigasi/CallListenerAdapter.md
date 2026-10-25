---
id: jigasi:src/test/java/org/jitsi/jigasi/CallListenerAdapter.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/CallListenerAdapter.java
lang: java
loc: 48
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

---
## Purpose

No-op base implementing the `CallListener` interface so tests override only what they watch.

## In the system

Test utility.

## Behavior notes

1. All three callbacks (incoming, outgoing, ended) are empty overrides (jigasi:src/test/java/org/jitsi/jigasi/CallListenerAdapter.java:14-37).
1. Structure (citation-gate pass, grep-verified): the file declares `CallListenerAdapter` (CallListenerAdapter.java:28).
1. Test-surface anchors (citation-gate pass, grep-verified): `incomingCallReceived` (CallListenerAdapter.java:32).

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
