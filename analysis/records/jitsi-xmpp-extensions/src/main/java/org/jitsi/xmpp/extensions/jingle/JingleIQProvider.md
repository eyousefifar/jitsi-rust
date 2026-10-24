---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java
lang: java
loc: 387
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jingle@urn:xmpp:jingle:1", "transport@urn:xmpp:jingle:transports:ice-udp:1", "payload-type@urn:xmpp:jingle:apps:rtp:1", "rtp-hdrext@urn:xmpp:jingle:apps:rtp:rtp-hdrext:0", "group@urn:xmpp:jingle:apps:rtp:grouping:0", "rtcp-mux@urn:xmpp:jingle:transports:ice-udp:1"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "jingle/transport-info.xml", "jingle/session-info-mute.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleAction.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SessionInfoType.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RemoteCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ZrtpHashPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/TransferredPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtcpFbPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SourceRidGroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/GroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/PayloadTypePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ParameterPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ExtmapAllowMixedPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/EncryptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CryptoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/DtlsFingerprintPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RawUdpTransportPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceCandidatePacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceRtcpmuxPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleRtcpmuxPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/InputEvtPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/MuteSessionInfoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CoinPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri/SourcePacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt]]"
---
## Purpose

The Smack IQ provider that parses incoming `jingle` IQs, plus one constructor that registers every Jingle-related extension provider into Smack's global `ProviderManager`. It is the parse-rule authority for the whole Jingle wire model.

## In the system

Registration is a side effect of construction: jicofo instantiates it in `Smack.registerXmppExtensions` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:132-136). The bridge registers only the transport-related subset itself (jitsi-videobridge:.../xmpp/Smack.kt:49-70). The parser (`doParse`) handles the `jingle` element; `DefaultPacketExtensionProvider` handles every registered child. The focus receives client Jingle IQs through this provider; that makes its parse behavior the compat surface for stock clients.

## Behavior notes

1. The constructor registers about thirty child providers. RTP description family: `description`, `payload-type`, `parameter`, `rtp-hdrext`, `extmap-allow-mixed`, `encryption`, `zrtp-hash`, `crypto`, `rtcp-fb`, `group` (JingleIQProvider.java:46-112, 194-198). Transport family: `transport` (ice-udp and raw-udp), `candidate` (ice and raw-udp), `remote-candidate`, `rtcp-mux` in both namespaces, `fingerprint`, `web-socket` (JingleIQProvider.java:114-147, 200-219). Others: `sctpmap`, `inputevt`, `conference-info`, `transfer`, `transferred`, `callid`, `ssrc-info`, `source`, `ssrc-group`, `rid-group`, and a second `parameter` registration in the source namespace (JingleIQProvider.java:80-84, 149-161, 170-191, 221-246).
2. `doParse` reads the four attributes, tolerates a null action (it stays null and the handler errors), and builds JIDs via `JidCreate.from` only when present (JingleIQProvider.java:263-283).
3. Child dispatch is by element name, with namespace checked only for `transfer` (JingleIQProvider.java:327-330); `content`, `reason`, `group` get dedicated providers (JingleIQProvider.java:314-349).
4. Session-info dispatch is namespace-first: any element in `urn:xmpp:jingle:apps:rtp:info:1` becomes a session-info; `mute`/`unmute` additionally read the `name` attribute and build a `MuteSessionInfoPacketExtension` (JingleIQProvider.java:351-372). `SessionInfoType.valueOf` throws on an unknown name in that namespace (JingleIQProvider.java:353); unverified whether the wrapping `SafeParseIqProvider` converts that into a stanza error or a parse failure.
5. Unknown children fall through to `PacketParserUtils.addExtensionElement`, which uses the registered providers or keeps a generic extension (JingleIQProvider.java:373-376). This is the forward-compat path (R-pr-003).
6. The loop ends at the `jingle` end tag (JingleIQProvider.java:379-383).
7. The provider list is global mutable state; both Smack apps construct `JingleIQProvider` once at startup, so double registration is idempotent in Smack but order-dependent with other providers of the same qname (unverified for Smack's override semantics).

## Rust design

No global registry. `crates/protocol` exposes one `fn parse_jingle_iq(parser) -> Result<JingleIq, ParseError>` with a hand-written child dispatcher mirroring facts 3-6, and the element models from the linked records. The registration side effect disappears: parsing is explicit at the xmpp crate's IQ router. Namespace-scoped dispatch (`info:1` family, fact 4) becomes an enum match; an unknown session-info element maps to a typed parse error so the caller can return `bad-request` exactly where upstream crashes or leaks the exception (fact 4's open point).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse `jingle` children in one streaming pass with borrowed attribute reads; no per-child provider lookup map (upstream resolves each child by qname through ProviderManager, JingleIQProvider.java:305-376) | Removes one hash lookup + dispatch object per child element | low | Checklist item 1: per-message cost; a `session-initiate` carries dozens of payload-type children per content, multiplied at docs/10 gate M5 |

## Tests and fixtures

No upstream test for this provider. Gate with fixtures: `jingle/session-initiate.xml` (contents, transport, payload types, group, fingerprint), `jingle/transport-info.xml`, and `jingle/session-info-mute.xml` (fact 4 with and without `name`). Each fixture must round-trip (R-pr-002) and must not break when an unknown child or attribute is injected (R-pr-003).

## Open questions

1. `SafeParseIqProvider` error behavior on a malformed session-info element name (fact 4): does Smack return `bad-request` or drop the stanza? Resolve by reading `SafeParseIqProvider` and Smack's IQ handling, then fix the Rust error mapping to match. resolved: provider half verified: SafeParseIqProvider wraps any unexpected parse exception into OtherSmackParsingException (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java:35-46); Smack's downstream error mapping stays blocked on the missing Smack clone — resolve when porting the xmpp crate
2. Whether the bridge's partial registration (jitsi-videobridge:.../xmpp/Smack.kt:49-70) is load-bearing — the bridge also receives full Jingle IQs from jicofo only in legacy Colibri1 flows. Resolve when porting the xmpp crate's provider set. resolved: the partial registration is load-bearing for colibri2: the bridge's Smack.kt registers the ICE-UDP transport/candidate/rtcp-mux/fingerprint extension providers whose elements are embedded inside conference-modify endpoint transports (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/xmpp/Smack.kt:49-75)
