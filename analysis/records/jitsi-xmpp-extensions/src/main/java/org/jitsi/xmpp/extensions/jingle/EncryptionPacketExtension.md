---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/EncryptionPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/EncryptionPacketExtension.java
lang: java
loc: 148
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["encryption@urn:xmpp:jingle:apps:rtp:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CryptoPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The `encryption` element inside an RTP `description` (XEP-0167 SDES container). It carries the `required` flag and a list of `crypto` children ([jitsi-xmpp-extensions:.../CryptoPacketExtension.java]).

## In the system

`RtpDescriptionPacketExtension` holds one optional instance, re-emits it in its named child order, and routes typed children into it (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/RtpDescriptionPacketExtension.java:62, 193-195, 224-225, 246). Parsing is registered in `JingleIQProvider` (jitsi-xmpp-extensions:.../JingleIQProvider.java:86-91). No jicofo or jitsi-videobridge main-tree code writes it (grep; the stack uses DTLS-SRTP), so it is the SDES parse-side compatibility surface.

## Behavior notes

1. Element `encryption`, namespace `urn:xmpp:jingle:apps:rtp:1`; attribute `required` (EncryptionPacketExtension.java:36-47).
2. `setRequired(true)` writes the attribute; `setRequired(false)` removes it, so the wire form is presence-only (EncryptionPacketExtension.java:94-100).
3. `isRequired` accepts both `true` and `1` (EncryptionPacketExtension.java:109-114).
4. `addCrypto` appends only when the list does not already contain an equal crypto; equality is the four-attribute equality of the crypto record (EncryptionPacketExtension.java:68-74).
5. Split storage: `cryptoList` is separate from the inherited child list. `addChildExtension` adds a crypto child to both (EncryptionPacketExtension.java:138-147), but a direct `addCrypto` adds only to `cryptoList` (EncryptionPacketExtension.java:68-74).
6. Consequence of fact 5: `getChildExtensions` returns only the inherited list (EncryptionPacketExtension.java:121-126), and `toXML` serializes exactly that list (AbstractPacketExtension.java:175-206). A crypto added through `addCrypto` alone never serializes. The parse path is safe because the generic provider calls `addChildExtension` (DefaultPacketExtensionProvider.java:129-136).

## Rust design

`pub struct Encryption { pub required: bool, pub cryptos: Vec<Crypto> }` in `crates/protocol`. One list, no split: parse appends (with upstream dedup), serialize writes the list in order. This removes the fact-5/6 divergence by construction; the observable parse-and-serialize behavior is unchanged. `required` serializes as the bare attribute when true and is omitted when false (fact 2). Accept `1` on parse (fact 3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Cold SDES path, bounded child list; per-message cost is the description's. |

## Tests and fixtures

No upstream test; the shared `encryption`/`crypto` fixture described in the CryptoPacketExtension record covers parse, dedup (fact 4), `required` presence forms (facts 2-3), and round-trip (R-pr-002).

## Open questions

- none.
