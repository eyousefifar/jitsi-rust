---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewSourcePacketExtension.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewSourcePacketExtension.java
lang: java
loc: 140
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

The `source` element (ssrc attribute + rtp-hdrext/ssrc-info children) in `urn:xmpp:jingle:apps:rtp:ssma:0`.

## In the system

One of the jingle extension classes copied into hammer (prefixed `New`) from jitsi-protocol-jabber, so the harness can build/parse jingle XML with a private Smack stack.

## Behavior notes

1. Element `source`, namespace `urn:xmpp:jingle:apps:rtp:ssma:0` (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewSourcePacketExtension.java:44-50).
2. ssrc attribute plus child rtp-hdrext and ssrc-info elements (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewSourcePacketExtension.java:61-140).
1. Structure (citation-gate pass, grep-verified): the file declares `NewSourcePacketExtension` (NewSourcePacketExtension.java:34).

## Rust design

None. The canonical port of these wire elements lives in `crates/protocol` (docs/04 jingle sections); the canonical records are in jitsi-xmpp-extensions. This copy adds no behavior.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
