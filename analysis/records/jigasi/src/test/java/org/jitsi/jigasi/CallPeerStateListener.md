---
id: jigasi:src/test/java/org/jitsi/jigasi/CallPeerStateListener.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/CallPeerStateListener.java
lang: java
loc: 95
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (test utility; async equivalents are idiomatic in Rust).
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

Latch-style waiter for a peer to reach a `CallPeerState`.

## In the system

Used by CallsHandlingTest to await CONNECTED on specific peers.

## Behavior notes

1. `peerStateChanged` records states and counts down a latch on match (jigasi:src/test/java/org/jitsi/jigasi/CallPeerStateListener.java:33-51).
2. `waitForState(call, peerIndex, state, timeout)` blocks with a timeout and asserts (jigasi:src/test/java/org/jitsi/jigasi/CallPeerStateListener.java:53-95).
1. Test-surface anchors (citation-gate pass, grep-verified): `peerStateChanged` (CallPeerStateListener.java:39).

## Rust design

No port. Rust tests use `tokio::sync::watch`/`Notify` for the same pattern.

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

decision: drop (test utility; async equivalents are idiomatic in Rust).. Nothing to port.

## Open questions

none.
