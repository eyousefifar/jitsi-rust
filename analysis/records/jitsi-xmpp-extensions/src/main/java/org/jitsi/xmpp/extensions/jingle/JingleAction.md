---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleAction.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jingle/JingleAction.java
lang: java
loc: 236
kind: source
priority: 0
target: protocol
subsystem: protocol.jingle
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003]
touchpoints: ["jingle@urn:xmpp:jingle:1"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/session-initiate.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQ.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JingleIQProvider.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/JinglePacketFactory.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JingleUtils.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
---

## Purpose

The enum of `action` attribute values of the `jingle` element (XEP-0166 plus four Jitsi extensions). It is the discriminator every Jingle IQ handler dispatches on.

## In the system

`JingleIQ` stores it and serializes it as the `action` attribute (JingleIQ.java:49, 141). `JingleIQProvider` parses it with `parseString` (JingleIQProvider.java:263-264, 272). `JinglePacketFactory` picks one per builder (JinglePacketFactory.java:178, 214, 249, 285, 317). The focus dispatches on it in `JingleSession.doProcessIq`: session-accept, session-info, session-terminate, transport-accept, transport-info, transport-reject, addsource/source-add, removesource/source-remove; unknown actions get `feature_not_implemented` with "Unsupported 'action'" (jicofo:.../JingleSession.kt:168, 206-209). `bad-request` is only for a missing action attribute (JingleSession.kt:140-146). `Participant` generates sids per session (jicofo:.../Participant.kt:370) and jicofo's `JingleUtils.kt` builds `session-initiate` and `transport-replace` directly with the enum (jicofo-common/.../JingleUtils.kt:28, 37).

## Behavior notes

1. Nineteen values: the fifteen XEP-0166 actions (content-accept/-add/-modify/-reject/-remove, description-info, security-info, session-accept/-info/-initiate/-terminate, transport-accept/-info/-reject/-replace) plus Jitsi's `addsource`, `removesource`, `source-add`, `source-remove` (JingleAction.java:32-185).
2. `toString` returns the wire string, used directly in XML (JingleAction.java:211-215).
3. `parseString` is a linear scan; it returns `null` for unknown values (JingleAction.java:228-235). XEP-0166 says the receiver must then return `bad-request`; the focus instead answers `feature_not_implemented` at JingleSession.kt:206-209, and `JingleIQProvider` tolerates a null action (JingleIQProvider.java:272) so the handler, not the parser, produces the error.
4. Javadoc carries the XEP constraints per action: no default value, `session-accept` must contain at least one `content` with one description and one transport, `content-add`/`content-remove` carry only the delta (JingleAction.java:97-111, 35-80).

## Rust design

`enum JingleAction` with `as_str` and `TryFrom<&str>`; unknown strings stay a parse error carried into the IQ-level error path, not a silent fallback. Keep all nineteen variants, including the four Jitsi extensions, because clients send `source-add`/`source-remove` on stock wire. Add a `is_jitsi_extension()` helper so the xmpp crate can log or reject them per deployment role if needed.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | One attribute parse per control message; a match on a short string is already optimal. |

## Tests and fixtures

No upstream test. Cover the nineteen round-trips and unknown-string rejection in the protocol crate unit tests; one `session-initiate` fixture asserts the `action` attribute (R-pr-002).

## Open questions

- none.
