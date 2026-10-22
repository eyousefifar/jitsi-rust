---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java
lang: java
loc: 88
kind: source
priority: 1
target: focus
subsystem: control.auth
status: done
decision: port
risk: low
requirements: [R-fc-003]
touchpoints: ["<conference> (http://jitsi.org/protocol/focus)", "session-invalid"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["focus-iq/"]
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SessionInvalidPacketExtension.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/util/ErrorResponse.java]]"
---

## Purpose

Static factory for the three XMPP error IQs the focus sends on the conference and login IQ paths. It centralizes the error shapes so the wire bytes stay identical to upstream jicofo.

## In the system

Pure static utility. No state. Callers: `ConferenceIqHandler` (not-authorized for unauthenticated room creation, jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt:269) and `AbstractAuthAuthority` (`verifySession` sends session-invalid and machine-UID mismatch errors, jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/AbstractAuthAuthority.java:381-405; logout sends session-invalid, lines 448-456).

## Behavior notes

1. `createNotAuthorizedError` builds a `not-authorized` error with an optional text message (jicofo:jicofo/src/main/java/org/jitsi/jicofo/auth/ErrorFactory.java:38-44).
2. `createSessionInvalidResponse` builds a `not-acceptable` error whose text is the literal "invalid session" and carries the application-specific `SessionInvalidPacketExtension` child (lines 55-66). Clients read this extension to trigger a re-login (lib-jitsi-meet:modules/xmpp/moderator.js:632-637); the extension element must survive the port.
3. `createNotAcceptableError` builds a plain `not-acceptable` error with the given message (lines 79-87).

## Rust design

One free function per response in `crates/focus::auth`: `not_authorized(iq, msg)`, `session_invalid(iq)`, `not_acceptable(iq, msg)`. Each returns a typed `IqError` stanza built from `crates/protocol` types, serialized with `quick-xml`. Preserve the exact condition, message text, and the `session-invalid` child element. Keep this as the single error factory so callers cannot drift from the wire shapes.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Error paths run only on rejected IQs, not per message. Checklist items 1-5 do not apply. |

## Tests and fixtures

No dedicated upstream test exists. The error shapes are covered by `jicofo/src/test/kotlin/org/jitsi/jicofo/auth/XMPPDomainAuthAuthorityTest.kt` (asserts `Condition.not_authorized`, session-invalid cases) and `jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt`. Fixture: one `focus-iq/` error response per factory method, with the `session-invalid` child.

## Open questions

none
