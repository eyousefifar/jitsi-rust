---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIqProvider.java
lang: java
loc: 107
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["mute iq@http://jitsi.org/jitmeet/audio", "mute iq@http://jitsi.org/jitmeet/video", "mute iq@http://jitsi.org/jitmeet/desktop"]
rust_crates: [quick-xml]
perf_items: 1
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIqTest.kt"]
fixtures_needed: ["focus-iq/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt]]"
---

## Purpose

The Smack IQ provider for all three mute namespaces. One generic parser parameterized by namespace; subclasses only supply the concrete IQ and its namespace (jitsi-xmpp-extensions:.../AbstractMuteIqProvider.java:25-36).

## In the system

`MuteIqProvider`, `MuteVideoIqProvider`, `MuteDesktopIqProvider` instantiate it with their namespaces (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt:23-43). The extensions repo registers all three under element `mute` (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:60-63); jicofo calls that registration from its Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:156). jicofo's `MuteIqHandler` then receives parsed `MuteIq` objects (jicofo:.../MuteIqHandler.kt:36-99).

## Behavior notes

1. Namespace check first: a mismatched namespace returns null, so Smack treats the stanza as unparseable rather than erroring (jitsi-xmpp-extensions:.../AbstractMuteIqProvider.java:45-51).
2. Only root element `mute` is accepted; anything else returns null (jitsi-xmpp-extensions:.../AbstractMuteIqProvider.java:53-77).
3. `jid` and `actor` attributes are optional; each parses through `JidCreate.from` when present (jitsi-xmpp-extensions:.../AbstractMuteIqProvider.java:60-72). An invalid JID throws inside `doParse`; `SafeParseIqProvider` wraps it into a `SmackParsingException` (jitsi-xmpp-extensions:.../SafeParseIqProvider.java:34-49).
4. The loop consumes events to the root end tag; a `TEXT_CHARACTERS` event sets `mute` via `Boolean.parseBoolean` (jitsi-xmpp-extensions:.../AbstractMuteIqProvider.java:79-103). Unknown child elements are skipped silently (R-pr-003).
5. Multiple text nodes overwrite `mute` with the last one (jitsi-xmpp-extensions:.../AbstractMuteIqProvider.java:96-101).

## Rust design

A shared `parse_mute_iq(input, namespace) -> Result<MuteIq, ParseError>` function in `crates/protocol`; the namespace check and the JID parsing become early returns and typed errors instead of nulls and wrapped exceptions. Keep fact 1's null-on-wrong-namespace semantics as a distinct `WrongNamespace` outcome so the XMPP crate can fall through to the next handler. Keep fact 4's skip-unknown-children behavior. `MuteMedia` enum selects the namespace; one function serves all three.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse from borrowed bytes into `Cow<str>` fields | Avoids one allocation per attribute on a per-event IQ | low | Checklist item 1: mute events spike when a moderator mutes many participants at once (docs/03-control-plane.md#104); still tiny next to media. |

## Tests and fixtures

Port `MuteIqTest.kt` (covers provider parse and serialization round trip). Fixtures (`focus-iq/`): mute IQ per namespace, one with unknown child element to pin fact 4, one with wrong namespace to pin fact 1.

## Open questions

none.
