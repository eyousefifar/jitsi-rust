---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProvider.java
lang: java
loc: 220
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: medium
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["conference@http://jitsi.org/protocol/focus", "property@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 2
tests_to_port: ["jitsi-xmpp-extensions/src/test/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIqProviderTest.java"]
fixtures_needed: ["xmpp/conference-iq.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/SafeParseIqProvider.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JigasiBundleActivator.java]]"
---
## Purpose

The Smack IQ provider for the `conference` element (`http://jitsi.org/protocol/focus`): the parse side of the join request that the jicofo `ConferenceIqHandler` handles (docs/03-control-plane.md#3 steps 2-4; docs/04-protocol-reference.md#9.1). It also hosts `getRoomJid`, the room-string-to-JID converter with its own validation quirks.

## In the system

The constructor self-registers in Smack's `ProviderManager` under `conference`/focus namespace (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:45-50); jicofo instantiates it during Smack bootstrap (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/Smack.kt:85). Parsed `ConferenceIq` objects flow to `ConferenceIqHandler` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:55-60). The data model is [ConferenceIq.md](ConferenceIq.md). Client-side builders write the same XML with Strophe (lib-jitsi-meet:modules/xmpp/moderator.js:217-252).

## Behavior notes

1. Namespace gate first: a non-focus namespace returns null (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:56-62); so does a root element other than `conference` (lines 64-67, 120-123).
2. Attribute reads use `StringUtils.isNotEmpty`, so an empty attribute (`session-id=''`) parses as absent (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:75-118). All eight attributes follow this rule; only `room` has no emptiness guard because `getRoomJid` validates it (lines 70-74).
3. `ready` parses through `Boolean.valueOf` — invalid text becomes `false`, not an error (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:87-92).
4. `<property name value>` children are collected on END_ELEMENT and skipped silently; other child elements are ignored without error (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:125-182; R-pr-003).
5. Property `name`/`value` attributes also use the isNotEmpty rule, so `value=''` is dropped (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:160-178).
6. `getRoomJid` splits on the last `@`: no `@` throws `XmppStringprepException` "wrong room name jid format"; a local part containing `@` throws "Localpart must not contain '@'" — a work-around for a jxmpp 1.0.1 bug (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:196-219).
7. `getRoomJid` builds an `EntityBareJid`, so stringprep validation of localpart/domain applies at parse time (jitsi-xmpp-extensions:.../ConferenceIqProvider.java:218).
8. The whole parse runs under `SafeParseIqProvider`, which converts any unexpected exception into `SmackParsingException` (jitsi-xmpp-extensions:.../SafeParseIqProvider.java:34-49) — a malformed room JID surfaces as a parse failure, not a crash.

## Rust design

`fn parse_conference_iq(input) -> Result<ConferenceIq, ConferenceIqParseError>` in `crates/protocol` over the `ConferenceIq` struct from [ConferenceIq.md](ConferenceIq.md). Error enum: `WrongNamespace`, `WrongElement`, `BadRoom { reason }`, `Malformed`. Map facts 1-3 exactly: `WrongNamespace` must be distinguishable so the IQ router can fall through; `BadRoom` mirrors `getRoomJid`'s two messages (fact 6); `ready` uses lenient bool parse (fact 3). Room JID validation: split at last `@`, reject missing `@` and `@` in localpart, then run the JID crate's stringprep — port the jxmpp bug guard verbatim until a conformance test proves it unneeded. Properties stay a `Vec` with the isNotEmpty drop rule (facts 4-5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Single-pass borrowed parse: attributes as `Cow<str>`, no intermediate property objects | Removes ~10 allocations per request IQ | low | Checklist items 1-2: docs/10 gate M5 (join storm 500/s) makes this the highest-rate custom IQ the focus parses. |
| Reject early on namespace/element before attribute scan | Skips work for foreign stanzas routed to this provider | low | Checklist item 5: at 10x scale the router sees many stanzas; the gate is two byte compares. |

Locks and syscalls: none applies (pure parse, checklist item 3-4).

## Tests and fixtures

Port `ConferenceIqProviderTest.java` (parse of room/ready/properties and round trip). Fixture `xmpp/conference-iq.xml` (already required by [ConferenceIq.md](ConferenceIq.md)): add a malformed-room case (`no-at`, `double-at`) and an empty-attribute case to pin facts 2, 3, 6.

## Open questions

1. `getRoomJid` allows uppercase and unescaped localparts only as far as `Localpart.from` accepts; clients may send percent-encoded room names (lib-jitsi-meet escapes MUC jids elsewhere). Confirm the escape contract with a stock-client capture when porting the MUC layer. blocked: escape contract needs a stock-client capture of percent-encoded room names (MUC layer port)
