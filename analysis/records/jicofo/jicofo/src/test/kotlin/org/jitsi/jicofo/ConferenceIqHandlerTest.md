---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt
lang: kt
loc: 177
kind: test
priority: 2
target: focus
subsystem: control.client-protocol
status: done
decision: port
risk: low
requirements: [R-fc-001]
touchpoints: ["conference@jitsi:colibri2"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/ConferenceRoomFilter.kt]]"
---

## Purpose

Kotest spec for `ConferenceIqHandler.handleConferenceIq`. It pins the room-domain filter, reserved brewery rooms, breakout-room component discovery, and the IQ error mapping. Wire behavior: which `conference` IQs get accepted versus which StanzaError condition they return.

## In the system

Acceptance check named in the source record's `tests_to_port`. Uses mockk for `FocusManager`, `XmppProvider`, and the Smack connection; `TaskPools.ioPool` is swapped for an in-place executor so async handling is deterministic (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:80-86).

## Behavior notes

1. A room in the conference MUC domain is accepted and `focusManager.conferenceRequest` is called exactly once (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:104-108).
2. A room in a tenant sub-domain (`conference.tenant.example.com`) is also accepted (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:109-113).
3. A room in a foreign domain (`internal.auth.example.com`) returns `bad-request`; no conference request runs (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:114-118).
4. A reserved brewery room returns `bad-request` even in an allowed domain (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:119-123).
5. A breakout-room domain is rejected until `componentsChanged` reports the `breakout_rooms` component, then accepted (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:124-133).
6. While service discovery is pending, the breakout room is accepted (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:134-138).
7. A handler exception still produces an `internal_server_error` IQ response sent to the original `from` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:140-152).
8. With the room filter disabled, any domain is accepted; brewery rooms stay rejected (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:153-165).
9. `RoomExistsException` maps to `conflict`; a generic exception maps to `internal_server_error` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/ConferenceIqHandlerTest.kt:166-175).

## Rust design

Port as `crates/focus::xmpp::conference_iq_handler::tests`. Replace mockk with small trait fakes: `FocusManagerView` (returns conference or error) and `XmppProviderView` (captures sent stanzas in a `Vec`). The handler returns `Result<ConferenceIq, StanzaErrorCondition>`; the catch-all at fact 7 becomes a `tokio` task wrapper that converts `JoinError`/panic-free errors to `internal_server_error`. Run each case with `tokio::test` and a current-thread runtime.

## Performance opportunities

none applies — a test file, not on any data path.

## Tests and fixtures

`tests_to_port` is empty because this record is the upstream test; the port target is `crates/focus::xmpp::conference_iq_handler::tests` (already listed in the source record's `tests_to_port`). Vectors worth keeping: room JIDs `testRoom@conference.example.com`, `testRoom@conference.tenant.example.com`, `testRoom@internal.auth.example.com`, `jibribrewery@conference.example.com`, `testRoom@breakout.example.com`; the error-condition map bad-request/conflict/internal_server_error. No fixtures.

## Open questions

none
