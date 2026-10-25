---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProvider.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProvider.java
lang: java
loc: 155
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
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactory.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockJitsiMeetTools.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockBasicTeleOpSet.java]]"

---
## Purpose

Mock protocol provider assembling the operation sets jigasi needs (telephony, MUC, JitsiMeet tools).

## In the system

Central fake: registration state, protocol name, and opt-in operation sets per protocol (JABBER adds MUC + Jabber tools, SIP adds SIP tools).

## Behavior notes

1. Registration is a state flip with events (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProvider.java:43-80).
2. The `include*` methods register operation-set implementations on demand (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProvider.java:117-144).
1. Structure (citation-gate pass, grep-verified): the file declares `MockProtocolProvider` (MockProtocolProvider.java:29).

## Rust design

No port. The Rust gateway takes trait objects; provider assembly disappears.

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
