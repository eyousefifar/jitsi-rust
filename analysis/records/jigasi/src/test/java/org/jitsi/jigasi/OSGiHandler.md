---
id: jigasi:src/test/java/org/jitsi/jigasi/OSGiHandler.java
repo: jigasi
path: src/test/java/org/jitsi/jigasi/OSGiHandler.java
lang: java
loc: 113
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: drop (OSGi test plumbing).
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jigasi:src/main/java/org/jitsi/jigasi/SipGateway.java]]"
  - "[[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactoriesActivator.java]]"

---
## Purpose

Boots a test OSGi framework with the mock protocol factories and exposes the SIP provider and gateway services.

## In the system

The setUp/teardown engine behind CallsHandlingTest.

## Behavior notes

1. `init()` starts an Apache Felix framework with `MockSipActivator` and the mock provider factories (jigasi:src/test/java/org/jitsi/jigasi/OSGiHandler.java:37-54).
2. `getSipProvider` looks the provider up by OSGi filter; `getSipGateway` fetches the `SipGateway` service (jigasi:src/test/java/org/jitsi/jigasi/OSGiHandler.java:95-111).
1. Structure (citation-gate pass, grep-verified): the file declares `OSGiHandler` (OSGiHandler.java:33).

## Rust design

No port (OSGi disappears). The Rust `crates/sip` tests construct the gateway directly with injected fakes.

Decision rationale: this file is JVM-framework or dead-code glue with no wire-visible behavior; the surrounding records cover the behavior the port must keep. Dropped per docs/11 rule 3.1.3.
Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| None applies | - | - | Test-only file: no production data path. |

## Tests and fixtures

decision: drop (OSGi test plumbing).. Nothing to port.

## Open questions

none.
