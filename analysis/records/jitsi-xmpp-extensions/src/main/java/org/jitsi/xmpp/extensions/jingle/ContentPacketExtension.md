---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/ContentPacketExtension.java
lang: java
loc: 288
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003, R-fc-004]
touchpoints: ["content@urn:xmpp:jingle:1"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/GroupPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/IceUdpTransportPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleUtils.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RTPHdrExtPacketExtension.java]]"
---

## Purpose

The Jingle `content` element (XEP-0166): one media description of the session. It groups the RTP description, the transport, and their attributes. The creator-plus-name pair is the content's identity across both parties.

## In the system

The focus builds offer contents in fixed order (audio, video, data) with `creator='initiator'`, `senders='both'`, and a placeholder transport ([jicofo:.../JingleOfferFactory.java] record facts 1-2; jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java:111-124). `JingleSession` sends contents inside `session-initiate` and `transport-replace` and attaches a BUNDLE group naming them (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt:259-275, 345-360). The focus maps received contents to media by lowercase name and pulls the transport from the first content that has one (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt:33-60). The bridge's colibri2 handler consumes the same offer shape (jitsi-videobridge:jvb/src/main/kotlin/org/jitsi/videobridge/colibri2/Colibri2ConferenceHandler.kt, file link; line-level detail unverified here). Parsing goes through `DefaultPacketExtensionProvider<ContentPacketExtension>` inside `JingleIQProvider.doParse` (jitsi-xmpp-extensions:.../JingleIQProvider.java:288-290, 314-319).

## Behavior notes

1. Attributes: `creator`, `disposition`, `name`, `senders` (ContentPacketExtension.java:38-53). `creator` allows only `initiator`/`responder` (lines 58-71); `senders` allows `initiator`/`none`/`responder`/`both` (lines 76-98).
2. The element is constructed with a null own namespace and inherits the enclosing `jingle` namespace on the wire; no `xmlns` attribute is written for it (ContentPacketExtension.java:105, 124, 142; AbstractPacketExtension.java:159-160).
3. `getCreator` uses `valueOf` and throws on a missing or unknown value (ContentPacketExtension.java:161-164).
4. `setSenders(null)` normalizes to `both` and writes it explicitly; `getSenders` returns null when the attribute is absent (ContentPacketExtension.java:265-287). Absent and `both` are therefore distinguishable on parse but not after a set-then-serialize round trip.
5. `disposition` defaults to `session` per the XEP; the class treats it as a free string (ContentPacketExtension.java:186-217).
6. Children ride the generic child-extension list: the RTP description, the ICE-UDP transport, and source elements. `GroupPacketExtension.addContents` deliberately copies only the `name` when building group children (GroupPacketExtension.java:118-128).
7. Every child without a registered provider is dropped on parse (DefaultPacketExtensionProvider.java:115-127), so unknown description/transport children vanish server-side (R-pr-003 boundary).
8. Attributes serialize in insertion order, nulls skipped (AbstractPacketExtension.java:160-168).

## Rust design

```rust
pub struct JingleContent {
    pub creator: Option<Creator>,      // initiator | responder
    pub disposition: Option<String>,   // default "session" at consumer level
    pub name: Option<String>,
    pub senders: Option<Senders>,      // initiator | none | responder | both
    pub children: Vec<XmlElement>,     // ordered: description, transport, sources
}
```

Enums `Creator` and `Senders` serialize verbatim; unknown enum strings stay raw strings with a typed accessor, so a foreign `senders` value round-trips instead of failing like fact 3 (this is a deliberate hardening; upstream throws). The creator-plus-name identity (class comment, ContentPacketExtension.java:147-157) becomes the content-map key in the focus's jingle session code, not here. `senders` defaults to `both` only at construction sites that had it (JingleOfferFactory); keep absence explicit.

## Performance opportunities

Checklist answers (docs/10-performance-playbook.md#5):

1. Allocations: per offer, three contents with their child trees; the largest fixed cost is re-reading config per join (see the JingleOfferFactory record's precompute idea).
2. Copies: none beyond string fields.
3. Locks/syscalls: none (plain data).
4. At 10x scale: join-storm gate M5 multiplies offer builds; reuse beats micro-optimizing the struct.
5. Technique table: none of S1-S9 apply (no packet or connection work here).

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache one serialized offer per `OfferOptions`/codec-config combination in the focus; clone contents per participant | Removes repeated XML build work per join | low | Checklist item 5: docs/10 gate M5 (join storm 500/s); contents differ only by the bridge transport, which is substituted later |

## Tests and fixtures

No dedicated upstream test in this repo; the behavior is covered by `jicofo/src/test/kotlin/org/jitsi/jicofo/codec/JingleOfferFactoryTest.kt` (listed in the JingleOfferFactory record). Fixture: `jingle/session-initiate.xml` with audio+video contents, creator/senders values, and a group naming them (R-pr-002).

## Open questions

- Whether any client parses `content` child order sensitively (description before transport). Upstream always writes description first (JingleOfferFactory.java:131-167); a stock-client capture resolves it. Currently unverified.
