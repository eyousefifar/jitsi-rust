---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferencePropertyPacketExtension.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferencePropertyPacketExtension.java
lang: java
loc: 107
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

The `parameter` child element (name/value attributes) of a conference IQ.

## In the system

Used inside the conference initiation IQ.

## Behavior notes

1. Element `parameter`, no namespace of its own (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/ConferencePropertyPacketExtension.java:33-50).
1. Structure (citation-gate pass, grep-verified): the file declares `ConferencePropertyPacketExtension` (ConferencePropertyPacketExtension.java:27).
1. Test-surface anchors (citation-gate pass, grep-verified): `setPropertyName` (ConferencePropertyPacketExtension.java:83).

## Rust design

None.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
