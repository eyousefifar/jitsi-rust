---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java
lang: java
loc: 369
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["transport@urn:xmpp:jingle:transports:ice-udp:1", "rtcp-mux@urn:xmpp:jingle:transports:ice-udp:1", "remote-candidate@urn:xmpp:jingle:transports:ice-udp:1", "fingerprint@urn:xmpp:jingle:apps:dtls:0"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port:
  - "jvb/src/test/kotlin/org/jitsi/videobridge/transport/ice/IceTransportRestartTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt"
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RemoteCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceRtcpmuxPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/DtlsFingerprintPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RawUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/ice/IceTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/transport/dtls/DtlsTransport.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Extensions.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
---
## Purpose

The Jingle ICE-UDP `transport` element (XEP-0176). It carries the ICE credentials (`ufrag`, `pwd`), the optional `ice-generation` restart tag, the candidate list, one `remote-candidate`, the `rtcp-mux` flag, DTLS fingerprints, and the colibri `web-socket` advertisement. It is the transport object both the bridge and the focus copy between Jingle and Colibri2 signaling.

## In the system

Parsing: registered as an extension provider in `JingleIQProvider`'s constructor (JingleIQProvider.java:114-119) and again directly in the bridge (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:49-53). Building, bridge side: `IceTransport.describe` writes `ufrag`, `pwd`, the restart generation, local candidates, and the `rtcp-mux` flag into an instance (jitsi-videobridge:.../IceTransport.kt:827-858); `DtlsTransport.describe` adds one `fingerprint` child (jitsi-videobridge:.../DtlsTransport.kt:198-215). Consuming, bridge side: `startConnectivityEstablishment` reads credentials and candidates and routes `ice-generation`-tagged updates to the pending restart bundle (IceTransport.kt:332-360). Focus side: `ColibriAllocation` holds one instance as the endpoint transport (jicofo:.../ColibriAllocation.kt:27-28), `Extensions.kt` reads it out of `conference-modified` responses, and `JingleSession` clones it into transport signaling with `copyDtls=true` (jicofo:.../JingleSession.kt:323). The colibri2 `Transport` element reuses this class as its inner element (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java).

## Behavior notes

1. Element `transport`, namespace `urn:xmpp:jingle:transports:ice-udp:1` (IceUdpTransportPacketExtension.java:37-43). `RawUdpTransportPacketExtension` subclasses it only to change the namespace (IceUdpTransportPacketExtension.java:103-107).
2. `ufrag` and `pwd` are plain string attributes (IceUdpTransportPacketExtension.java:114-147).
3. `ice-generation` tags which ICE restart round the credentials belong to. The restart initiator allocates and increments it; the peer echoes it when signaling its rotated credentials, so stale answers are discarded. Absent means `GENERATION_UNSPECIFIED` = -1 (IceUdpTransportPacketExtension.java:55-68, 154-169).
4. Candidates live in an `ArrayList` guarded by the object monitor. `getCandidateList` returns a defensive copy (IceUdpTransportPacketExtension.java:75-76, 203-241).
5. `getChildExtensions` merges base-class children with either the candidate list or the single `remote-candidate`; when candidates exist, `remote-candidate` is not serialized (IceUdpTransportPacketExtension.java:176-194).
6. `addChildExtension` dispatches on runtime type. `RemoteCandidatePacketExtension` must be tested first because it extends `CandidatePacketExtension`; everything else falls through to the base list (IceUdpTransportPacketExtension.java:271-283).
7. `isRtcpMux` matches a child by element name only, ignoring namespace (IceUdpTransportPacketExtension.java:291-300).
8. `cloneTransportAndCandidates(src, copyDtls)` clones via reflection, copies non-remote candidates, re-creates each `web-socket` child from its URL, re-adds `rtcp-mux`, and copies DTLS fingerprints only when `copyDtls` is set (IceUdpTransportPacketExtension.java:332-368).

## Rust design

One owned struct in `crates/protocol`:

`struct IceUdpTransport { ufrag: Option<String>, pwd: Option<String>, ice_generation: Option<i32>, candidates: Vec<Candidate>, remote_candidate: Option<RemoteCandidate>, rtcp_mux: bool, fingerprints: Vec<DtlsFingerprint>, websockets: Vec<WebSocket>, extra_children: Vec<Unknown> }`.

- Namespace parameterization: the type is shared with raw-udp, so parse/serialize take the namespace (or an enum `TransportFlavor::IceUdp | RawUdp`).
- Facts 5-6 collapse into explicit fields; the "candidates shadow remote-candidate on serialization" rule (fact 5) must be kept in the serializer because `transport-info` messages rely on it.
- Replace the two-argument clone with an explicit `fn clone_for_signaling(src, copy_dtls: bool)`; a plain `Clone` derive would silently copy DTLS fingerprints where upstream drops them by default, breaking the focus's offer/answer flow.
- Unknown children stay in a forward-compat bucket (R-pr-003).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Return candidate slices instead of copying the list per read (upstream clones on every `getCandidateList`, IceUdpTransportPacketExtension.java:235-241) | Removes one list copy per signaling message | low | Checklist items 1-2: control plane, so per-message; matters at docs/10 gate M5 (join storm 500/s) multiplied by contents |

No section 2 packet-path technique applies: this file never touches media bytes. The transport handshake itself (ICE, DTLS) lives in the bridge crate records.

## Tests and fixtures

No upstream unit test covers this class directly. Its behavior is gated by the two restart tests in `tests_to_port`, which exercise fact 3 end to end through the bridge and focus. Required fixtures (`jingle/session-initiate.xml`): a `session-initiate` with a transport carrying `ufrag`, `pwd`, `ice-generation`, several candidates, one fingerprint, and `rtcp-mux`; plus a `transport-info` with candidates only (fact 5 shape). Reuse the colibri2 transport fixture from [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java]].

## Open questions

1. Whether any deployed client serializes `ice-generation` with a non-integer value; the upstream int parse defaults to -1 on garbage (IceUdpTransportPacketExtension.java:168, via `getAttributeAsInt`). Resolve with a captured stanza corpus test (R-pr-002). blocked: needs a captured stanza corpus (R-pr-002); nothing in the corpus sends non-integer ice-generation
