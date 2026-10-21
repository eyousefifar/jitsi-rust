---
id: jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ReservationErrorPacketExt.java
repo: jitsi-xmpp-extensions
path: src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ReservationErrorPacketExt.java
lang: java
loc: 85
kind: source
priority: 1
target: protocol
subsystem: protocol.focus
status: done
decision: port
risk: low
requirements: [R-pr-001, R-pr-002, R-pr-003, R-xs-025]
touchpoints: ["reservation-error@http://jitsi.org/protocol/focus"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/reservation-error.xml"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceIq.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_reservations.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/moderator.js]]"
---

## Purpose

The `reservation-error` extension that reports a reservation-system rejection inside a conference IQ error. It carries one integer attribute `error-code` and uses the `conference` namespace (jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ReservationErrorPacketExt.java:31-42).

## In the system

The producer in this checkout is the Prosody reservations plugin, which tags the error stanza `reservation-error` with `error-code` in the focus namespace (jitsi-meet:resources/prosody-plugins/mod_reservations.lua:354-366). The consumer is the client: `moderator.js` finds `error>reservation-error`, maps it to `RESERVATION_ERROR(error-code, text)`, and stops retrying (lib-jitsi-meet:modules/xmpp/moderator.js:554-558; session contract in [[lib-jitsi-meet:modules/xmpp/moderator.js]]). Current jicofo has no producer for this class (grep over jicofo main sources, 2026-10 checkout). R-xs-025 owns the `crates/xmpp` reservations component that must emit it.

## Behavior notes

1. `setErrorCode(-1)` removes the attribute; any other value writes it (ReservationErrorPacketExt.java:66-76).
2. `getErrorCode` returns -1 when the attribute is absent (ReservationErrorPacketExt.java:81-84). Absent and -1 are therefore indistinguishable.
3. The attribute rides the `AbstractPacketExtension` map, so serialization order is insertion order and the value is the integer's decimal string (org.jitsi.xmpp.extensions.AbstractPacketExtension.java:164-172, 314-327).

## Rust design

`struct ReservationError { error_code: Option<i64> }` in `crates/protocol`. Use `Option<i64>`, not a default -1, so absence stays expressible; document that stock readers collapse both to -1 (fact 2). The `crates/xmpp` reservations port emits the error exactly as mod_reservations.lua does (fact line 354-366).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist items 1-5: one error stanza per rejected conference request; rare path. |

## Tests and fixtures

No upstream test. Fixture `analysis/fixtures/xmpp/reservation-error.xml`: an IQ error carrying the extension with `error-code`, and one without the attribute. Round-trip (R-pr-002) plus a `crates/xmpp` conformance check against mod_reservations output.

## Open questions

Which `error-code` values do real reservation systems use? Resolve from the reservation system integration docs or a capture (unverified).
