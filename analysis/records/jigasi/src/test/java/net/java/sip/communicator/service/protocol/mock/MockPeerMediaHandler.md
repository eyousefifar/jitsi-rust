---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockPeerMediaHandler.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockPeerMediaHandler.java
lang: java
loc: 64
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (stub).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCallPeer.java]]"

---
## Purpose

Media-handler stub returning null transport managers.

## In the system

Satisfies the `CallPeerMediaHandler` contract without media for the fakes.

## Behavior notes

1. Transport managers are null; the error helper rethrows `OperationFailedException` (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockPeerMediaHandler.java:22-42).
1. Structure (citation-gate pass, grep-verified): the file declares `MockPeerMediaHandler` (MockPeerMediaHandler.java:27).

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

decision: drop (stub).. Nothing to port.

## Open questions

none.
