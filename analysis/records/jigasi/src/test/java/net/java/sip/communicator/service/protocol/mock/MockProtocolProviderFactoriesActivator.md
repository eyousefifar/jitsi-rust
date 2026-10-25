---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactoriesActivator.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactoriesActivator.java
lang: java
loc: 77
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (OSGi plumbing).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactory.java]]"

---
## Purpose

OSGi activator registering mock SIP and XMPP provider factories.

## In the system

Boots the fakes inside the test OSGi framework used by [[jigasi:src/test/java/org/jitsi/jigasi/OSGiHandler.java]].

## Behavior notes

1. Registers one `MockProtocolProviderFactory` per protocol name (JABBER, SIP) as an OSGi service (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactoriesActivator.java:14-40).
1. Structure (citation-gate pass, grep-verified): the file declares `MockProtocolProviderFactoriesActivator` (MockProtocolProviderFactoriesActivator.java:31).
1. Test-surface anchors (citation-gate pass, grep-verified): `start` (MockProtocolProviderFactoriesActivator.java:39).

## Rust design

No port (OSGi does not exist in the Rust port).

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

decision: drop (OSGi plumbing).. Nothing to port.

## Open questions

none.
