---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/SmackV4InteroperabilityLayer.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/SmackV4InteroperabilityLayer.java
lang: java
loc: 78
kind: source
priority: 2
target: shared
subsystem: hammer.xmpp
status: done
decision: reference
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

Shim that registers legacy smack extension providers under the Smack 4 provider framework.

## In the system

Called once at startup so the copied extension classes parse; see the New* extensions in the same package.

## Behavior notes

1. Registers provider classes for the jingle and conference extensions through the Smack provider manager (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/SmackV4InteroperabilityLayer.java:26-78).
2. Test-surface anchors (citation-gate pass, grep-verified): `addExtensionProvider` (SmackV4InteroperabilityLayer.java:39), `addIQProvider` (SmackV4InteroperabilityLayer.java:55).

## Rust design

None. Rust parses XML with xmpp-rs; no provider registry exists.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
