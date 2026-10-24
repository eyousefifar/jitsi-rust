---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RemoteCandidatePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/RemoteCandidatePacketExtension.java
lang: java
loc: 43
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["remote-candidate@urn:xmpp:jingle:transports:ice-udp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/UdpCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java]]"
---
## Purpose

The `remote-candidate` element of the ICE-UDP transport namespace. A thin subclass of `CandidatePacketExtension` that pins a different element name; all fields are inherited ([jitsi-xmpp-extensions:.../CandidatePacketExtension.java] record).

## In the system

Registered as its own provider, distinct from the regular `candidate` provider (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java:142-147). `IceUdpTransportPacketExtension` stores at most one and dispatches it before the plain candidate check, because it extends the base class (IceUdpTransportPacketExtension.java:84, 274-276). The colibri1 JSON bridge channel round-trips it as part of the transport (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONSerializer.java:546-547).

## Behavior notes

1. `ELEMENT = "remote-candidate"` and `NAMESPACE = IceUdpTransportPacketExtension.NAMESPACE` (`urn:xmpp:jingle:transports:ice-udp:1`) (RemoteCandidatePacketExtension.java:28-34; RawUdpTransportPacketExtension.java:28-30 shows the sibling namespace pattern).
2. The transport serializes the remote candidate separately from the candidate list; `getCandidateList`-based copies deliberately exclude it (`if (!(srcCand instanceof RemoteCandidatePacketExtension))`, IceUdpTransportPacketExtension.java:341-343).
3. All attribute semantics, the candidate type vocabulary, and parse rules are inherited from the base class record; nothing is overridden here (RemoteCandidatePacketExtension.java:23-43).
4. It is a jingle-only element. The bridge never produces one: its ICE agent announces candidates through the transport element, and remote-candidate is a legacy connectivity-check artifact (no producer grep hit in jitsi-videobridge; unverified whether any current stock client still sends it).

## Rust design

Same shape as the ICE candidate record's plan: one `Candidate` struct plus a namespace/element discriminator (`enum CandidateNs { IceUdp, RawUdp, Remote }`). The transport model holds `remote_candidate: Option<Candidate>` as a separate field, not inside the candidates list, so fact 2's exclusion rule becomes a type invariant instead of an instanceof check.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Data carrier parsed at most once per transport update; cost is dominated by the shared Candidate struct. |

## Tests and fixtures

No upstream unit test for this subclass. Round-trip a transport containing one `candidate` plus one `remote-candidate` inside the `jingle/session-initiate.xml` fixture family (R-pr-002); the colibri JSON serializer path already exercises the same type (fact 3 of the base record).

## Open questions

1. Whether any current client sends `remote-candidate` at all; resolve during the M2 Jingle conformance replay against lib-jitsi-meet. Until then the port keeps parse support (R-pr-003). resolved: no sender in the corpus: grep over jicofo, lib-jitsi-meet and jigasi finds no remote-candidate writer; parse support stays per R-pr-003
