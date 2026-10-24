---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/UdpCandidatePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/UdpCandidatePacketExtension.java
lang: java
loc: 44
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["candidate@urn:xmpp:jingle:transports:raw-udp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RemoteCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RawUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---
## Purpose

The `candidate` element of the raw-UDP transport namespace (`urn:xmpp:jingle:transports:raw-udp:1`). A thin subclass of `CandidatePacketExtension` that pins the namespace; all fields are inherited ([jitsi-xmpp-extensions:.../CandidatePacketExtension.java] record).

## In the system

Registered as its own provider under the raw-udp namespace (JingleIQProvider.java:135-140); the element name is identical to the ICE candidate's, so namespace alone decides the type (UdpCandidatePacketExtension.java:29-35). `RawUdpTransportPacketExtension` extends the ICE transport class, so candidate collection and cloning are inherited from it (RawUdpTransportPacketExtension.java:22-38). No server component uses raw-udp: a repo-wide grep finds no `RawUdpTransportPacketExtension` or `UdpCandidatePacketExtension` reference in jicofo or jitsi-videobridge. Raw-UDP is the legacy pre-ICE P2P transport; stock Jitsi deployments use ICE-UDP.

## Behavior notes

1. `ELEMENT` equals the base `"candidate"`; `NAMESPACE` equals `RawUdpTransportPacketExtension.NAMESPACE` (`urn:xmpp:jingle:transports:raw-udp:1`) (UdpCandidatePacketExtension.java:29-35; RawUdpTransportPacketExtension.java:28-30).
2. Attribute semantics are fully inherited from the base candidate record; raw-udp candidates use `id`, `ip`, `port`, and `generation` in practice, but nothing narrows them here (unverified at this layer — the base class is open).
3. Provider dispatch is namespace-keyed with the same element name as ICE candidates (fact 1's registration pair, JingleIQProvider.java:129-140).
4. The ICE transport's child dispatch accepts it as a plain `CandidatePacketExtension` because it extends the base; only `RemoteCandidatePacketExtension` is checked first (IceUdpTransportPacketExtension.java:274-276). Raw-udp candidates therefore land in the shared candidate list.

## Rust design

Same shape as the ICE candidate record's plan: one `Candidate` struct plus a transport-namespace discriminator (`CandidateNs::RawUdp`). No separate Rust type. Parse support exists for wire completeness (R-pr-001, R-pr-003); the bridge never generates one.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Legacy-path data carrier; at most a handful per session, and none in current deployments. |

## Tests and fixtures

No upstream test for this subclass. One round-trip case in the `jingle/session-initiate.xml` fixture family: a raw-udp transport with one candidate parses and re-serializes under the raw-udp namespace (R-pr-002).

## Open questions

1. Whether raw-udp appears in any current client signaling at all (lib-jitsi-meet negotiates ice-udp). Resolve during the M2 conformance replay; parse support stays regardless (R-pr-003). resolved: no raw-udp sender in the corpus (grep over jicofo and lib-jitsi-meet finds none); parse support stays per R-pr-003
