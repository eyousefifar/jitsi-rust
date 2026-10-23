---
id: jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt
repo: jicofo
path: jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt
lang: kt
loc: 326
kind: test
priority: 2
target: focus
subsystem: focus.testing
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriTranslationTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt]]"

---
## Purpose

In-memory fake colibri2 bridge: answers `ConferenceModifyIQ` with stateful `ConferenceModifiedIQ` responses and colibri2-tagged errors.

## In the system

The bridge double behind the colibri specs. It enforces bridge-side semantics the real JVB follows, which is what makes the session-manager specs meaningful.

## Behavior notes

1. Create on an existing meetingId returns a `conflict` error; modify on a missing one returns `item_not_found` with `Colibri2Error(CONFERENCE_NOT_FOUND)` (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt:48-68).
2. Errors carry a `Colibri2Error` extension so the client can tell bridge errors from XMPP layer errors (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt:69-75).
3. Conference create responds with feedback sources carrying random audio/video SSRCs (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt:93, 286).
4. Endpoint create without a transport is `bad_request`; duplicate endpoint ids conflict; explicit SCTP roles other than server are `feature_not_implemented` and specific SCTP ports are rejected (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt:108-133).
5. Expire semantics: conference expire removes it; a non-create modify that empties the endpoint set also expires the conference (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt:81-101).
6. Relays are tracked per mesh id and can describe their transports for relay pairing tests (jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt:178-277).

## Rust design

Port as a Rust test fixture `FakeColibri2Server` implementing the same request/response state machine over the `crates/protocol` colibri2 types. It is the reference oracle for `crates/bridge`'s colibri2 side in cross-crate tests.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Port the error/conflict/expire semantics verbatim; they encode real bridge behavior. Fixtures: none (it generates responses).

## Open questions

none.
