---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/CoinPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/CoinPacketExtension.java
lang: java
loc: 63
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["conference-info@urn:xmpp:coin:1"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
---

## Purpose

The COIN conference-information element (`conference-info`, namespace `urn:xmpp:coin:1`) with the `isfocus` attribute. Stock clients use it to recognize a peer as a conference focus.

## In the system

Parsed, never written, by the server stack. `JingleIQProvider` registers a provider for the element (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java:156-161) and handles it as a direct child of `jingle` (JingleIQProvider.java:334-338). Grep found no writer or reader in the jicofo and jitsi-videobridge main trees; the focus marks itself through the MUC and `conference` IQ protocol instead. Other components' use: unverified.

## Behavior notes

1. Element `conference-info`, namespace `urn:xmpp:coin:1` (CoinPacketExtension.java:31-36).
2. Attribute `isfocus` serializes as `true`/`false` from the boolean constructor (CoinPacketExtension.java:41, 58-62).
3. The element parses anywhere a generic extension is accepted, and specially inside a `jingle` IQ (JingleIQProvider.java:334-338). Parsed children land as generic child extensions on the `JingleIQ` (JingleIQProvider.java:332-337).
4. The class adds no child handling of its own; everything else is inherited attribute storage (CoinPacketExtension.java:47-62).

## Rust design

`pub struct Coin { pub isfocus: Option<bool> }` in `crates/protocol` plus generic unknown-attribute preservation. It exists for wire fidelity on the client-to-server path (R-pr-001); no server logic consumes it, so parse-and-ignore suffices.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One-attribute data class on a cold legacy path. |

## Tests and fixtures

No upstream test. `fixtures_needed` is empty: no server component emits this element, so no server-side golden file is required. A client capture containing `isfocus` can be added to the jingle conformance corpus later.

## Open questions

- Does any stock client send `conference-info` with extra COIN children the port must round-trip? A lib-jitsi-meet / Strophe capture would resolve it. Until then, preserve unknown attributes and skip unknown children, matching the generic provider (DefaultPacketExtensionProvider.java:115-127).
