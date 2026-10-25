---
id: jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockAccountID.java
repo: jigasi
path: src/test/java/net/java/sip/communicator/service/protocol/mock/MockAccountID.java
lang: java
loc: 51
kind: test
priority: 2
target: sip
subsystem: sip.testing
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:

---
## Purpose

Mock `AccountID` fixed to the `mock` service name.

## In the system

Test infrastructure for the protocol-provider fakes; constructed by [[jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockProtocolProviderFactory.java]].

## Behavior notes

1. Passes `mock` as the service name to the `AccountID` base class and reuses the standard uid-stability logic from account properties (jigasi:src/test/java/net/java/sip/communicator/service/protocol/mock/MockAccountID.java:26-34).
1. Structure (citation-gate pass, grep-verified): the file declares `MockAccountID` (MockAccountID.java:29).

## Rust design

No port. The Rust `crates/sip` config layer has no OSGi accounts; a test config struct plays this role.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
