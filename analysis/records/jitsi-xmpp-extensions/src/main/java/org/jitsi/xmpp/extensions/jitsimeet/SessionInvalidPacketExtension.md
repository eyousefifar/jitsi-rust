---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SessionInvalidPacketExtension.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SessionInvalidPacketExtension.java
lang: java
loc: 47
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["session-invalid@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["jicofo/jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt"]
fixtures_needed: ["xmpp/logout.xml"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/LogoutIq.java]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
---

## Purpose

Marker extension for the application error `session-invalid`: the `session-id` a client presented is not valid (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SessionInvalidPacketExtension.java:20-25). Element `session-invalid`, namespace `http://jitsi.org/protocol/focus` (:33-38). No attributes, no text.

## In the system

jicofo produces it in `ErrorFactory.createSessionInvalidResponse`: a `not-acceptable` stanza error with this extension attached (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java:56-66). `AbstractAuthAuthority` returns that response when `processLogoutIq` sees an unknown session (AbstractAuthAuthority.java:450-455) and on invalid login sessions. The client acts on it: `moderator.js` drops the saved session id and retries the conference request when the error carries `session-invalid` (lib-jitsi-meet:modules/xmpp/moderator.js:586, 498-521). The upstream auth test asserts the extension is present in the error (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt:140-142).

## Behavior notes

1. The element carries no data; its presence is the signal (SessionInvalidPacketExtension.java:43-46). Parse and serialize are empty-element cases of the base class (org.jitsi.xmpp.extensions.AbstractPacketExtension.java:179-188).
2. Wire position is inside `<error>` of an IQ error response, next to the XMPP condition `not-acceptable` (ErrorFactory.java:59-64).

## Rust design

A unit-like `SessionInvalid` marker in `crates/protocol` plus one helper that builds the full error envelope (condition `not-acceptable`, text "invalid session", extension attached), so the `crates/focus` auth store cannot emit the condition without the extension (fact 2 is the client-visible contract).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: an empty marker element on an error path; nothing to optimize. |

## Tests and fixtures

Port the XMPPDomainAuthAuthorityTest session-invalid case (:140-142). Share the `xmpp/logout.xml` fixture: one `session-invalid` error response for an unknown session id. Gates the port (R-pr-002).

## Open questions

none.
