---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceCandidatePacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/IceCandidatePacketExtension.java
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
touchpoints: ["candidate@urn:xmpp:jingle:transports:ice-udp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The `candidate` element of the ICE-UDP transport namespace (`urn:xmpp:jingle:transports:ice-udp:1`). It is a thin subclass that pins the namespace; all fields live in the base class ([jitsi-xmpp-extensions:.../CandidatePacketExtension.java]).

## In the system

The bridge builds one per advertised local candidate in `LocalCandidate.toCandidatePacketExtension` and attaches it to the transport element (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt:1176-1207). Parsing is registered by both the bridge and the focus-side jingle provider (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:54-59; jitsi-xmpp-extensions:.../JingleIQProvider.java:128-133). The colibri1 JSON channel reuses this class to decode bridge-channel candidates (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/json/JSONDeserializer.java:114).

## Behavior notes

1. `ELEMENT` equals the base `"candidate"` and `NAMESPACE` equals `IceUdpTransportPacketExtension.NAMESPACE` (IceCandidatePacketExtension.java:29-35; IceUdpTransportPacketExtension.java:37-38).
2. The namespace is the only wire difference from raw-udp and remote candidates; providers dispatch on element plus namespace (jitsi-videobridge:.../Smack.kt:49-71).
3. All attribute semantics, the type ordering, and the parse rules are inherited; see the base record. Attribute values stay strings in the generic attribute map until a typed getter runs (jitsi-xmpp-extensions:.../CandidatePacketExtension.java:123-380).

## Rust design

Do not mirror the inheritance. Use one `Candidate` struct (from the base record) plus a namespace discriminator on the wire model: `enum CandidateNs { IceUdp, RawUdp, Remote }`. Parse and serialize pick the namespace string from the discriminator. This preserves the wire form without three Java subclasses (docs/07 section 3, own stanza model).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Data carrier only; per-message cost dominated by the shared `Candidate` struct. |

## Tests and fixtures

No upstream test for this subclass. Round-trip a `candidate` list inside `jingle/session-initiate.xml` and a `conference-modify` transport (`colibri2/`); both are needed by the base record's fixtures anyway (R-pr-002).

## Open questions

- none.
