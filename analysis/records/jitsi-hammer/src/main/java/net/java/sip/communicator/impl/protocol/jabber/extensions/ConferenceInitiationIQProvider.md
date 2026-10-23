---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQProvider.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQProvider.java
lang: java
loc: 48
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
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQ.java]]"

---
## Purpose

Smack provider that parses the `conference` IQ.

## In the system

Pairs with [[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQ.java]].

## Behavior notes

1. Parses child `parameter` extensions into the IQ (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQProvider.java:34-48).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
