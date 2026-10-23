---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt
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
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ColibriAndJingleXmppConnection.kt]]"

---
## Purpose

Test harness wiring a real `JitsiMeetConferenceImpl` to mock XMPP, mock chat rooms, and a scripted bridge selector.

## In the system

Used by ConferenceTest, ConferenceVisitorsTest, and IceRestartTest. Provides member add/remove that also completes Jingle session-accepts.

## Behavior notes

1. The harness joins a mock chat room per room JID and exposes visitor providers per node name, each with its own visitor XMPP domain (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt:36-70).
2. Visitors component IQ extensions (connect/disconnect vnode) are captured for assertions (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt:56-78).
3. `addParticipants(n)` adds chat-room members and completes each Jingle session with a session-accept from the remote participant double (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt:124-133).
4. The conference runs against a scripted `BridgeSelector` returning a fixed bridge JID (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt:109-114).

## Rust design

Port as the shared `ConferenceHarness` fixture in `crates/focus` tests: real conference actor plus fake XMPP responders. It is the substrate for the conference specs.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
