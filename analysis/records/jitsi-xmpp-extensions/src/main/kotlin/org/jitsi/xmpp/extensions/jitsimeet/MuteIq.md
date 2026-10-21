---
id: jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt
repo: jitsi-xmpp-extensions
path: src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt
lang: kt
loc: 43
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003, R-fc-008]
touchpoints: ["mute iq@http://jitsi.org/jitmeet/audio", "mute iq@http://jitsi.org/jitmeet/video", "mute iq@http://jitsi.org/jitmeet/desktop"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIqTest.kt"]
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt]]"
---

## Purpose

The three concrete mute IQ classes and their providers. Each subclass adds only a namespace constant to `AbstractMuteIq`: `MuteIq` (`http://jitsi.org/jitmeet/audio`), `MuteVideoIq` (`http://jitsi.org/jitmeet/video`), `MuteDesktopIq` (`http://jitsi.org/jitmeet/desktop`) (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt:18-43). All share element name `mute`.

## In the system

jicofo registers all three providers at boot (`registerMuteIqProviders`, jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:60-64, called from jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt). jicofo's `MuteIqHandler` parses client mute requests and builds focus-to-victim IQs with these classes; clients handle the same three namespaces in `strophe.emuc` (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:55-61). All element behavior lives in [AbstractMuteIq.md](../../java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.md).

## Behavior notes

1. The only class-specific state is the namespace constant; element, attributes (`jid`, `actor`), and text body come from the abstract base (jitsi-xmpp-extensions:.../MuteIq.kt:18-43; AbstractMuteIq.java:34-87).
2. Each provider is a one-line factory over `AbstractMuteIqProvider<MuteIq>` with the same namespace (jitsi-xmpp-extensions:.../MuteIq.kt:23-25, 32-34, 41-43).
3. Registration is under element name `mute` for all three namespaces, so the namespace alone discriminates the media type on the wire (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/Smack.kt:60-64).

## Rust design

Fold into the `crates/protocol` `MuteIq` struct from the AbstractMuteIq record: a `media: MuteMedia` enum (Audio/Video/Desktop) replaces the three subclasses and picks the namespace. No separate types. Provider dispatch keys on `(element, namespace)` like the Smack provider table.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: thin namespace shells over an already-reviewed IQ; one object per user action, no data path. |

## Tests and fixtures

Port `MuteIqTest.kt`; it round-trips all three namespaces. Fixtures (`focus-iq/`): one mute IQ per namespace, per the AbstractMuteIq record. Covers R-fc-008.

## Open questions

none.
