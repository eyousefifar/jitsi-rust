---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCallPeer.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockCallPeer.java
lang: java
loc: 171
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (mock double).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCall.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockPeerMediaHandler.java]]"

---
## Purpose

Mock call peer: address/URI/display identity plus `CallPeerState` transitions with events.

## In the system

Peer half of the fakes; its `setState` fires the change events jigasi's state listeners rely on.

## Behavior notes

1. Identity accessors return fixed values; state changes fire `CallPeerChangeEvent`s (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCallPeer.java:124-131).
2. Hold/hold-off and direction are no-ops or fixed values (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCallPeer.java:138-158).
1. Structure (citation-gate pass, grep-verified): the file declares `MockCallPeer` (MockCallPeer.java:30).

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

decision: drop (mock double).. Nothing to port.

## Open questions

none.
