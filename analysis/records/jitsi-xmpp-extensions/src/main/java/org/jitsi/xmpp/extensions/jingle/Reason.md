---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/Reason.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/Reason.java
lang: java
loc: 182
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002]
touchpoints: ["reason@urn:xmpp:jingle:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-terminate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/ReasonProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
---

## Purpose

The enum of machine-readable `reason` values (XEP-0166) carried inside a `jingle` element by `ReasonPacketExtension`. It is how the focus tells a client why a session terminated.

## In the system

`ReasonPacketExtension` wraps one `Reason` plus optional human text (ReasonPacketExtension.java:37-56). `ReasonProvider` parses it. `JinglePacketFactory` picks `BUSY`, `SUCCESS`, `CANCEL` for its terminate wrappers (JinglePacketFactory.java:104-190). The focus picks reasons at teardown: `SUCCESS` on normal end and on moving a participant (jicofo:.../conference/JitsiMeetConferenceImpl.java:1380, 2429), `GONE` when the client vanished (JitsiMeetConferenceImpl.java:1110), `EXPIRED` on conference expiry (JitsiMeetConferenceImpl.java:2818), `GENERAL_ERROR` on internal failure (JitsiMeetConferenceImpl.java:2351), and `UNDEFINED` with no text when only the local session dies (jicofo:.../conference/Participant.kt:366).

## Behavior notes

1. Eighteen values: the seventeen XEP reasons (alternative-session, busy, cancel, connectivity-error, decline, expired, failed-application, failed-transport, general-error, gone, incompatible-parameters, media-error, security-error, success, timeout, unsupported-applications, unsupported-transports) plus `UNDEFINED("undefined")` (Reason.java:33-132).
2. `toString` returns the wire string (Reason.java:156-160).
3. `parseString` returns `UNDEFINED` for unknown values — never null (Reason.java:174-181). This is the forward-compat rule: an unknown reason parses instead of failing.
4. `alternative-session` should carry the alternative sid as the `<sid/>` child text, per the enum javadoc (Reason.java:27-33); the wrapper owns that text slot (ReasonPacketExtension.java:51-56).

## Rust design

`pub enum Reason` with `as_str` and `fn parse(s) -> Reason` mapping unknowns to `Undefined` (fact 3). The parse-must-not-fail rule is the load-bearing part: a client-sent reason this code does not know must still round-trip or default, never drop the terminate. Pair it with `ReasonPacketExtension`'s text field.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One attribute parse per terminate message. |

## Tests and fixtures

No upstream test. Unit tests: all eighteen round-trips plus unknown-string -> `Undefined` (fact 3). Fixture `jingle/session-terminate.xml` (reason `success` with text) is shared with [[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]].

## Open questions

- none.
