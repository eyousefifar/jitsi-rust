---
id: jigasi:src/test/java/org/jitsi/jigasi/OutCallListener.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/OutCallListener.java
lang: java
loc: 74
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

Captures the outgoing `Call` created by the gateway.

## In the system

Binds to telephony and exposes `getOutgoingCall(timeout)`.

## Behavior notes

1. `outgoingCallCreated` stores the call and completes a latch (jigasi:src/test/java/org/jitsi/jigasi/OutCallListener.java:29-73).
2. Test-surface anchors (citation-gate pass, grep-verified): `bind` (OutCallListener.java:35), `incomingCallReceived` (OutCallListener.java:57).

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
