---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQ.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQ.java
lang: java
loc: 121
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
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java]]"
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQProvider.java]]"
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferencePropertyPacketExtension.java]]"

---
## Purpose

The `conference` IQ (namespace `http://jitsi.org/protocol/focus`) the fake user sends to request/inspect a conference.

## In the system

Sent by [[jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java]] after joining the MUC; carries `parameter` children.

## Behavior notes

1. Element `conference`, namespace `http://jitsi.org/protocol/focus` (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQ.java:37-42).
2. Holds a list of `ConferencePropertyPacketExtension` parameters (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferenceInitiationIQ.java:60-100).
1. Structure (citation-gate pass, grep-verified): the file declares `ConferenceInitiationIQ` (ConferenceInitiationIQ.java:31).

## Rust design

Reference only. The same `conference` IQ family is owned by the jicofo/colibri records; see `crates/protocol` conference-iq model when porting that namespace.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
