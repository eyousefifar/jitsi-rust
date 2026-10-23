---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt
lang: kt
loc: 138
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
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt]]"
  - "[[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/mock/TestColibri2Server.kt]]"

---
## Purpose

Mock XMPP endpoint that answers colibri2 IQs with the fake bridge and Jingle IQs with per-peer `RemoteParticipant` doubles.

## In the system

The transport behind [[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt]]. Each remote participant records received Jingle IQs and can build session-accept/source-add/source-remove replies.

## Behavior notes

1. `ConferenceModifyIQ` goes to the colibri2 fake; `JingleIQ` goes to (or creates) the recipient's `RemoteParticipant`; everything else is unanswered (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt:44-55).
2. Each participant starts with one audio and one video source from a shared SSRC counter (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt:57-66).
3. `createSessionAccept` mirrors the offer's audio/video contents, adds its sources, and answers the DTLS fingerprint with a mutated copy plus rtcp-mux (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt:88-138).

## Rust design

Port as a Rust test double over the `crates/xmpp` stanza types: an `IqResponder` that dispatches colibri2 vs jingle, and a `RemoteParticipant` state machine. Reuse the FakeColibri2Server fixture.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. The session-accept construction encodes what lib-jitsi-meet actually sends; keep the mutated-fingerprint trick.

## Open questions

none.
