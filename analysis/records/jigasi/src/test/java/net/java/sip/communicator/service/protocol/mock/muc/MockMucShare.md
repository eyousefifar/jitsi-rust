---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMucShare.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMucShare.java
lang: java
loc: 125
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

Shares member presence across all `MockMultiUserChat` instances with the same room name, like one real MUC room seen from several providers.

## In the system

Lets a test simulate the focus and the gateway in the same room.

## Behavior notes

1. `nextRoomCreated` registers a chat and replays existing members to it (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMucShare.java:48-63).
2. Presence changes broadcast joined/left to the other grouped chats (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/muc/MockMucShare.java:65-108).
1. Structure (citation-gate pass, grep-verified): the file declares `MockMucShare` (MockMucShare.java:33).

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
