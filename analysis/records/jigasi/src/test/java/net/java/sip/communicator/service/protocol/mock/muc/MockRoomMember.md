---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockRoomMember.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockRoomMember.java
lang: java
loc: 105
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (test double).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMultiUserChat.java]]"

---
## Purpose

Chat-room member double with settable role and identity fields.

## In the system

Member objects fired in presence events.

## Behavior notes

1. Identity accessors return constructor values; role is mutable (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockRoomMember.java:34-101).
1. Structure (citation-gate pass, grep-verified): the file declares `MockRoomMember` (MockRoomMember.java:25).
1. Test-surface anchors (citation-gate pass, grep-verified): `setRole` (MockRoomMember.java:83).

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

decision: drop (test double).. Nothing to port.

## Open questions

none.
