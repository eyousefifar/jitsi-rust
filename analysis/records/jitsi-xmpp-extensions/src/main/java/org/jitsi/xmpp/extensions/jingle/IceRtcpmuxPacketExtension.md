---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceRtcpmuxPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/IceRtcpmuxPacketExtension.java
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
touchpoints: ["rtcp-mux@urn:xmpp:jingle:transports:ice-udp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleRtcpmuxPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The empty `rtcp-mux` flag element inside an ICE-UDP `transport` (XEP-0176 + RFC 5761 multiplexing). Presence on the wire is the only information.

## In the system

The bridge always adds the flag when it advertises a transport (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt:855). The focus checks `IceUdpTransportPacketExtension.isRtcpMux` and inserts the flag when a received transport lacks it (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt:52-59; the upstream comment asks "Is this still needed?"). Providers registered in both processes (jitsi-videobridge:.../Smack.kt:60-65; jitsi-xmpp-extensions:.../JingleIQProvider.java:200-205).

## Behavior notes

1. Element `rtcp-mux`, namespace `urn:xmpp:jingle:transports:ice-udp:1` (IceRtcpmuxPacketExtension.java:30-36).
2. No attributes and no children; the serialized form is the empty element (base class close-empty path, AbstractPacketExtension.java:176-186).
3. A separate class, `JingleRtcpmuxPacketExtension`, covers the same element name in the RTP description namespace; both are registered (JingleIQProvider.java:200-212).
4. `isRtcpMux` matches by element name only, ignoring namespace (IceUdpTransportPacketExtension.java:291-300). A foreign `rtcp-mux` child would satisfy it; in practice only the ice-udp one nests here.
5. `cloneTransportAndCandidates` re-creates the flag on the clone (IceUdpTransportPacketExtension.java:352-356).

## Rust design

A unit marker: `pub struct RtcpMux;` on the transport model, or simply `pub rtcp_mux: bool` on `IceUdpTransport`. Prefer the bool: the flag has no state, and the wire serializer emits `<rtcp-mux/>` when true. Keep the two-namespace distinction by making the description-level mux a separate flag on the RTP description model.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Constant-size flag; no allocation, no locks, no syscalls. |

## Tests and fixtures

No upstream test. The flag appears in every session-initiate and colibri2 transport fixture; assert the empty-element form (R-pr-002).

## Open questions

- none.
