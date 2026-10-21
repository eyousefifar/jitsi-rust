---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RawUdpTransportPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/RawUdpTransportPacketExtension.java
lang: java
loc: 50
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["transport@urn:xmpp:jingle:transports:raw-udp:1", "candidate@urn:xmpp:jingle:transports:raw-udp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/UdpCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The XEP-0177 raw-UDP `transport` element. It is `IceUdpTransportPacketExtension` with only the namespace changed; it inherits everything, including candidate handling that actually expects ICE candidates.

## In the system

Registered in `JingleIQProvider` alongside its `candidate` element (`UdpCandidatePacketExtension`) (JingleIQProvider.java:121-140). No jicofo, bridge, jigasi, or jibri main-tree code constructs it; it exists so a raw-udp peer's offers parse instead of erroring. Jitsi deployments negotiate ICE-UDP only, so this is parse-tolerance surface (docs/04 section 2, XEP-0176 vs XEP-0177).

## Behavior notes

1. Element `transport`, namespace `urn:xmpp:jingle:transports:raw-udp:1`; the subclass only supplies the namespace through the protected base constructor (RawUdpTransportPacketExtension.java:36-49; IceUdpTransportPacketExtension.java:103-107).
2. Everything else is inherited: `ufrag`/`pwd` attributes, candidate children, `rtcp-mux` detection, and the clone helper (IceUdpTransportPacketExtension.java:114-368). Strictly, XEP-0177 has no `ufrag`/`pwd`; the inherited getters are simply unused on this namespace (unverified against the XEP text; the class imposes no restriction).
3. `JinglePacketFactory`'s javadoc mentions raw-udp only as the historical fallback target of `transport-replace` (the mention is in JingleAction.java:156-165, not JinglePacketFactory).

## Rust design

Same `Transport` model as ice-udp, parameterized by a `TransportFlavor` enum (see the IceUdpTransport record). Parse raw-udp into the flavor-tagged struct; serialize with the raw-udp namespace. Do not implement a raw-udp transport engine in the bridge: parse-only tolerance is the parity behavior.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Inert parse surface; no hot path. |

## Tests and fixtures

No upstream test. One round-trip fixture: a raw-udp `transport` with one `candidate` (`UdpCandidatePacketExtension`), asserting the namespace and the inherited candidate parsing. Low value but cheap; it protects the forward-compat path (R-pr-003).

## Open questions

- Whether any current stock client can still offer raw-udp. Resolve by grepping `lib-jitsi-meet` and capturing a session; if none, keep the parse fixture only.
