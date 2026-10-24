---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/colibri2/Transport.java
lang: java
loc: 233
kind: source
priority: 0
target: protocol
subsystem: protocol.colibri2
status: done
decision: replace
risk: high
requirements: [R-pr-001, R-pr-002]
touchpoints: ["transport@jitsi:colibri2", "transport@urn:xmpp:jingle:transports:ice-udp:1", "web-socket@http://jitsi.org/protocol/colibri"]
rust_crates: [quick-xml]
perf_items: 2
tests_to_port: ["src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java"]
fixtures_needed: ["colibri2/transport-create", "colibri2/transport-restart-refusal"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/IqProviderUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/AbstractConferenceEntity.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/WebSocketPacketExtension.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONSerializer.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/colibri2/json/Colibri2JSONDeserializer.kt]]"
---
## Purpose

The `<transport>` element (namespace `jitsi:colibri2`): the ICE/DTLS transport description of one endpoint or relay. Three request attributes — `ice-controlling`, `use-unique-port`, `ice-restart` — plus an ICE-UDP child transport (candidates, DTLS fingerprints, rtcp-mux, and the v1 `web-socket` advertisement) and an optional [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]] child (jitsi-xmpp-extensions:.../Transport.java:30-60, 104-112).

## In the system

A child of any conference entity (`AbstractConferenceEntity.getTransport`, jitsi-xmpp-extensions:.../AbstractConferenceEntity.java:128-131). The focus builds it in four places: endpoint create with the full ICE-UDP extension (jicofo:.../Colibri2Session.kt:147-158), participant update (Colibri2Session.kt:187), ICE restart (`setIceRestart(true)`, Colibri2Session.kt:215), and relay create with `use-unique-port`/`ice-controlling`/SCTP (Colibri2Session.kt:607, 694-701). The bridge requires a transport on create, reads `iceControlling` for endpoint creation, applies transport-info, handles `ice-restart` last, and decides whether the response carries a transport (Colibri2ConferenceHandler.kt:190-204, 273-277, 317-359). Parsed by a generic provider registered at IqProviderUtils.java:166-167.

## Behavior notes

1. Element `transport`, namespace `jitsi:colibri2` (jitsi-xmpp-extensions:.../Transport.java:30-40).
2. Attributes `ice-controlling`, `use-unique-port`, `ice-restart` default false and are serialized only when non-default; absent parses as false (Transport.java:45-72, 85-113, 130-153).
3. `ice-restart` is make-before-break: a new ICE agent with fresh credentials while the old one carries media (Transport.java:63-66). The bridge arms the restart only after everything else in the request can succeed, because arming rotates advertised credentials (Colibri2ConferenceHandler.kt:317-331; handler record fact 14).
4. The response refusal protocol is wire-visible: a `conference-modified` that omits `<transport>` for an endpoint means the restart was declined; a present transport means started or kept (Colibri2ConferenceHandler.kt:345-359; the focus routes the two cases to different outcomes, jicofo:.../Colibri2Session.kt:209-236).
5. The ICE-UDP child reuses the Jingle element: namespace `urn:xmpp:jingle:transports:ice-udp:1`, element name `transport`. `ufrag` and `pwd` are attributes of that inner element, not of the colibri2 wrapper, along with `ice-generation` (restart round tagging; absent means unspecified, `-1`) (jingle/IceUdpTransportPacketExtension.java:37-68). Candidates, DTLS fingerprints, rtcp-mux, and the `web-socket` advertisement (v1 namespace `http://jitsi.org/protocol/colibri`, attributes `url` and `active`) are children of the inner transport (IceUdpTransportPacketExtension.java:348-364; colibri/WebSocketPacketExtension.java:28-40).
6. The class does no validation: the generic provider parses attributes and registered children (IqProviderUtils.java:166-167). SCTP policy is the bridge's (fact 5 of the Sctp record).
7. Only one ICE-UDP child and one Sctp child are retrievable (`getChildExtension` returns the first match); extra children are retained but ignored by these accessors (Transport.java:158-167).

## Rust design

`decision: replace`. In `crates/protocol`: `struct Transport { ice_controlling: bool, use_unique_port: bool, ice_restart: bool, ice_udp: Option<IceUdpTransport>, sctp: Option<Sctp> }`. `IceUdpTransport { ufrag, pwd, ice_generation: Option<i32>, candidates: Vec<Candidate>, fingerprints: Vec<DtlsFingerprint>, rtcp_mux: bool, web_socket: Option<WebSocketAdvertisement> }` reuses the shared jingle models. Serialize the three flags with skip-if-false (fact 2). Fact 3's ordering and fact 4's presence/absence refusal live in the handler and focus ports, but this type must allow a transport-less endpoint in responses, so `Option` is the wire truth, never a default. Parse fact 7 as "first child wins" to mirror the accessors.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse candidates and fingerprints straight into typed structs with reserved Vecs | The candidate list is the largest repeated child on create; removes growth reallocations per endpoint join | low | Checklist item 1: candidates scale with host interfaces x components; join storms parse one transport per endpoint (docs/10#6 gate M5) |
| On ICE-restart KEEP_EXISTING responses, reuse the parsed request transport bytes when credentials are unchanged | Skips a full rebuild of the response transport tree per restart | medium | Checklist item 2: one of two serializations removed on the restart path; must byte-match upstream output, so gate behind a round-trip test |

Checklist answers: per transport, allocations are the two child objects plus one per candidate/fingerprint. Copies: one. Locks and syscalls: none. At 10x scale, create requests with many candidates dominate this file's cost; the response path doubles it. No section 2-4 technique applies (control-plane XML only).

## Tests and fixtures

Round-trip in `src/test/java/org/jitsi/xmpp/extensions/colibri2/Colibri2IQTest.java` (worklist item); the focus-side restart response handling is covered by `ColibriV2SessionManagerTest` (jicofo worklist). Risk is high, so fixtures are mandatory (docs/11 rule 3.1.4): `colibri2/transport-create` — endpoint create transport with ufrag/pwd, two candidates, one `fingerprint`, `rtcp-mux`, the `web-socket` advertisement, and an `sctp` child; `colibri2/transport-restart-refusal` — a `conference-modified` whose endpoint carries no `<transport>` beside one that does (fact 4, cross-checked against the jicofo fallback path).

## Open questions

1. Whether `use-unique-port` is ever set on endpoint transports (observed only on relay transports in jicofo). Resolve by grepping jicofo for `setUseUniquePort`; currently unverified. resolved: use-unique-port is set only on relay transports: the single setUseUniquePort call site is inside relay.setTransport (jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Colibri2Session.kt:692-701)
2. Who writes and consumes `ice-generation` end to end (the focus sets it on restart per ColibriV2SessionManager.kt:861-901 (validation side; the answer-tagging write is at :988-1015); confirm the bridge echo path). Resolve when the Relay/ICE-restart records are written; the field itself is verified at jingle/IceUdpTransportPacketExtension.java:53-68. resolved: full chain verified: the focus tags the restart round on its answer transport (ColibriV2SessionManager.kt:988-1028), the bridge applies only generation-tagged updates to a pending restart agent (IceTransport.kt:338-357, 551-614) and describes its new transport with the generation stamped (IceTransport.kt:841-851), and the focus validates the echo's monotonicity and records lastAnsweredIceGeneration (ColibriV2SessionManager.kt:861-901, 1014-1028)
