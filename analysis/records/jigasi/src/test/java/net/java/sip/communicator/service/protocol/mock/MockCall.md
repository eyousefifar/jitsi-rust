---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCall.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockCall.java
lang: java
loc: 85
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
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockBasicTeleOpSet.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCallPeer.java]]"

---
## Purpose

Mock `MediaAwareCall` whose peers are `MockCallPeer`s; no media.

## In the system

Carrier of call state in the protocol fakes; `hangup` ends the call and disconnects every peer.

## Behavior notes

1. `isConferenceFocus` is always false and sound-level listeners are ignored (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCall.java:19-33).
2. `hangup` sets `CALL_ENDED` and disconnects all peers (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockCall.java:43-49).
1. Structure (citation-gate pass, grep-verified): the file declares `MockCall` (MockCall.java:27).

## Rust design

No port; the Rust test double is a plain enum-state struct.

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
