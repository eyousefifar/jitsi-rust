---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewIceUdpTransportPacketExtension.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewIceUdpTransportPacketExtension.java
lang: java
loc: 341
kind: source
priority: 2
target: shared
subsystem: hammer.jingle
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

The ICE-UDP `transport` element: ufrag/pwd, rtcp-mux, candidates, fingerprint.

## In the system

One of the jingle extension classes copied into hammer (prefixed `New`) from jitsi-protocol-jabber, so the harness can build/parse jingle XML with a private Smack stack.

## Behavior notes

1. Element `transport` in the ICE-UDP namespace with ufrag/pwd attributes (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewIceUdpTransportPacketExtension.java:45-78).
2. Children: candidates, rtcp-mux, fingerprint (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewIceUdpTransportPacketExtension.java:264-341).
1. Structure (citation-gate pass, grep-verified): the file declares `NewIceUdpTransportPacketExtension` (NewIceUdpTransportPacketExtension.java:33).

## Rust design

None. The canonical port of these wire elements lives in `crates/protocol` (docs/04 jingle sections); the canonical records are in jitsi-xmpp-extensions. This copy adds no behavior.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
