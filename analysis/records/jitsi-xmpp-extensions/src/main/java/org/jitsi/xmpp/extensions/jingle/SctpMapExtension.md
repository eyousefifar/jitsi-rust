---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java
lang: java
loc: 170
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["sctpmap@urn:xmpp:jingle:transports:dtls-sctp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml", "colibri2/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtensionProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/colibri2/Sctp.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
---

## Purpose

The `sctpmap` element of the jingle SCTP datachannel transport (XEP-0343, draft): the SCTP port, protocol, and stream count for the data content of a jingle session (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java:21-40).

## In the system

It lives in the client-facing jingle data content, as a child of the transport. jicofo adds it in `ParticipantInviteRunnable.updateOffer` once the bridge allocation returns the SCTP port (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:453-467); the placeholder data content in `JingleOfferFactory` deliberately omits it ([jicofo:.../JingleOfferFactory.md] fact 6). The bridge-side counterpart is the colibri2 `sctp` element ([jitsi-xmpp-extensions:.../colibri2/Sctp.md]): the bridge learns the port from allocation, and no jitsi-videobridge code reads `sctpmap` (repo grep finds no use). Registered at JingleIQProvider.java:80-84 so Smack tolerates the element in client stanzas (R-pr-003).

## Behavior notes

1. Element `sctpmap`, namespace `urn:xmpp:jingle:transports:dtls-sctp:1` (SctpMapExtension.java:34-40).
2. Attributes: `number` (SCTP port), `protocol`, `streams` (SctpMapExtension.java:45-55). Field defaults are `port = -1`, `protocol = ""`, `streams = -1` (SctpMapExtension.java:60-71).
3. Serialization always emits the namespace; `String.valueOf(int)` never returns null, so `optAttribute` writes the defaults literally: `number="-1"`, `streams="-1"`, `protocol=""` when unset (SctpMapExtension.java:95-109).
4. The `Protocol` enum has exactly one value, `WEBRTC_CHANNEL("webrtc-datachannel")` (SctpMapExtension.java:153-169).
5. The wire port value is written with `String.valueOf(int)`; getters return raw ints with no validation (SctpMapExtension.java:102, 111-144).
6. Producer values upstream: port from the colibri allocation, protocol `WEBRTC_CHANNEL`, streams `1024` (ParticipantInviteRunnable.java:463-466).

## Rust design

`struct SctpMap { port: Option<u16>, protocol: Option<String>, streams: Option<u16> }` in `crates/protocol`, plus a `SctpProtocol` enum with the single `WebrtcDatachannel` variant and an open-string fallback (R-pr-003). It pairs one-to-one with the colibri2 `Sctp { port, role }` type; the focus converts allocation state to both shapes at once. `-1` sentinels become `Option`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One small attribute-only element per session setup; per-message cost, not per-packet. |

## Tests and fixtures

No upstream unit test. Round-trip fixture: the `data` content of `jingle/session-initiate.xml` with a complete `sctpmap` (number/protocol/streams), plus a variant with `streams` absent (fact 3's absent-attribute path). Also covers the colibri2 side through the `colibri2/` fixture family (R-pr-002).

## Open questions

- none.
