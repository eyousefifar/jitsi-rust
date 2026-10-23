---
id: jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/NewJingleUtils.java
repo: jitsi-hammer
path: src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/NewJingleUtils.java
lang: java
loc: 702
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
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/extensions/jingle/NewPayloadTypePacketExtension.java]]"
  - "[[jitsi-hammer:src/main/java/org/jitsi/hammer/FakeUser.java]]"
  - "[[jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/HammerJingleUtils.java]]"

---
## Purpose

SDP <-> jingle mapping helpers used to build the fake user's session-accept.

## In the system

Static helpers over the New* extension types: formats from payload types, directions from senders, RTP extensions.

## Behavior notes

1. `getRtpDescription` builds a description from a MediaFormat set (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/NewJingleUtils.java:62-88).
2. `extractFormats`/`payloadTypeToMediaFormat` map payload-type elements to media formats (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/NewJingleUtils.java:89-255).
3. `getSenders`/`getDirection` translate between jingle senders and MediaDirection (jitsi-hammer:src/main/java/net/java/sip/communicator/impl/protocol/jabber/jinglesdp/NewJingleUtils.java:302-702).

## Rust design

Reference for the payload-type/senders mapping tables when porting jingle SDP glue in `crates/protocol`; the canonical behavior is also covered by jitsi's own jingleutils records.

## Performance opportunities

None applies. Load-test tool code; not on the shipped server data path.

## Tests and fixtures

decision: reference. jitsi-hammer is a load-test harness, not shipped code. No Rust port; no upstream tests to port. Its value is behavioral reference for load testing our bridge (docs/10 section 6 M3 gate uses jitsi-hammer semantics).

## Open questions

none.
