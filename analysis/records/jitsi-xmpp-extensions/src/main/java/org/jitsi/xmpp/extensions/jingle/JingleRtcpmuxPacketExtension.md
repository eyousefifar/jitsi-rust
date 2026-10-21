---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleRtcpmuxPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/JingleRtcpmuxPacketExtension.java
lang: java
loc: 46
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["rtcp-mux@urn:xmpp:jingle:apps:rtp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceRtcpmuxPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The `rtcp-mux` flag inside an RTP `description` (XEP-0167 + RFC 5761), as opposed to the same-named element inside the ICE-UDP `transport`. Same name and shape, different namespace; both must be modeled.

## In the system

Registered as its own extension provider because the namespace decides placement (JingleIQProvider.java:207-212). Sibling of `IceRtcpmuxPacketExtension` (its record documents the transport-level twin). No server code constructs it; the focus reads the description-level flag when interpreting offers, unverified because the read path goes through generic child queries.

## Behavior notes

1. Element `rtcp-mux`, namespace `urn:xmpp:jingle:apps:rtp:1` (taken from `RtpDescriptionPacketExtension.NAMESPACE`) (JingleRtcpmuxPacketExtension.java:30-36; RtpDescriptionPacketExtension.java:35).
2. No attributes, no children; the serialized form is the empty element (base class, AbstractPacketExtension.java:142-186).
3. `IceUdpTransportPacketExtension.isRtcpMux` matches by element name only, so a description-level `rtcp-mux` placed in a transport would satisfy it; namespaces keep them apart in practice (IceUdpTransportPacketExtension.java:291-300).

## Rust design

A `pub rtcp_mux: bool` on the RTP description model. The serializer emits `<rtcp-mux/>` in the description namespace when set. Keep the transport-level flag separate; do not unify the two namespaces into one field.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Constant-size flag; no allocation, locks, or syscalls. |

## Tests and fixtures

No upstream test. The `jingle/session-initiate.xml` fixture must carry `rtcp-mux` in both places (description and transport) and round-trip both (R-pr-002).

## Open questions

- none.
