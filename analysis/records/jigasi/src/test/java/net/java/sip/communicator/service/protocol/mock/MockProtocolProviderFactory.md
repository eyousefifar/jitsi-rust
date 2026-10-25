---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactory.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactory.java
lang: java
loc: 91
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
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProvider.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockAccountID.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactoriesActivator.java]]"

---
## Purpose

Factory creating `MockProtocolProvider`s with protocol-appropriate operation sets.

## In the system

Installs telephony always; MUC + Jabber tools for JABBER; SIP tools for SIP.

## Behavior notes

1. `createService` builds the provider and includes operation sets by protocol name (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactory.java:44-66).
2. Account install/modify are unsupported (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactory.java:27-42).
1. Structure (citation-gate pass, grep-verified): the file declares `MockProtocolProviderFactory` (MockProtocolProviderFactory.java:29).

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
