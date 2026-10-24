---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIq.java
lang: java
loc: 143
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-fc-008]
touchpoints: ["mute iq@http://jitsi.org/jitmeet/audio", "mute iq@http://jitsi.org/jitmeet/video", "mute iq@http://jitsi.org/jitmeet/desktop"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jitsi-xmpp-extensions/src/test/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIqTest.kt"]
fixtures_needed: ["focus-iq/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AbstractMuteIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

The Smack `IQ` shell of the `<mute>` element. One abstract class serves all three mute namespaces (`http://jitsi.org/jitmeet/audio|video|desktop`; subclasses in MuteIq.kt:18-43, matching docs/04-protocol-reference.md#3 row `<mute>`). It carries `jid`, optional `actor`, and a `mute` boolean in the element text.

## In the system

`MuteIq`, `MuteVideoIq`, `MuteDesktopIq` extend it with only a namespace constant (jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/MuteIq.kt:18-43). jicofo's `MuteIqHandler` parses client requests through it and builds the focus-to-victim notification IQ with `createMuteIq(mediaType)` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt:36-99, 179-185). Clients receive mute IQs through `strophe.emuc` handlers registered on the three namespaces (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:55-61) and send focus-directed ones through ChatRoom (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2533-2558).

## Behavior notes

1. Element name is fixed `mute`; the namespace comes from the subclass constructor (jitsi-xmpp-extensions:.../AbstractMuteIq.java:34, 64-67).
2. Serialization writes `jid` and `actor` only when set, then opens the element and appends `mute.toString()` as text (jitsi-xmpp-extensions:.../AbstractMuteIq.java:70-87).
3. A null `mute` throws NPE at serialization: `mute.toString()` on line 84 runs unguarded. jicofo's handler comment confirms it ("Do not use toXML() here, it throws when the mute field is missing", jicofo:.../MuteIqHandler.kt:112-113).
4. `mute` is a nullable `Boolean`; null means "no action included", which is invalid per javadoc but representable (jitsi-xmpp-extensions:.../AbstractMuteIq.java:108-124).
5. `actor` is optional and identifies the muting peer; jicofo sets it to the requester's JID on the notification IQ (jicofo:.../MuteIqHandler.kt:132-140).
6. The provider parses the text body with `Boolean.parseBoolean`, so any text other than "true" (case-insensitive) is false (jitsi-xmpp-extensions:.../AbstractMuteIqProvider.java:96-102).

## Rust design

One `MuteIq` struct in `crates/protocol` with `media: MuteMedia` (audio/video/desktop enum picking the namespace), `jid: Option<Jid>`, `actor: Option<Jid>`, `mute: Option<bool>`. Serialize `Option` fields exactly per fact 2. The IQ envelope stays in the shared stanza layer. Replace the NPE trap with an explicit error type on `to_xml` when `mute` is `None`; keep the wire shape unchanged. Parser accepts any text for `mute` (fact 6) to stay wire-compatible with odd clients.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: small control IQ, one object per user action, no locks, no syscalls, no per-packet path. |

## Tests and fixtures

Port `MuteIqTest.kt`; it round-trips the mute IQ. Required fixtures (`focus-iq/`): one `mute` IQ set per namespace with `jid`+`actor`, and one without `actor`. Covers fact 2 and R-fc-008.

## Open questions

1. Whether any deployed client sends `mute` as an attribute instead of text; the model has no attribute slot (jitsi-xmpp-extensions:.../AbstractMuteIq.java:34-59). Resolve with a stock-client capture. blocked: needs a stock-client capture (R-pr-002)
