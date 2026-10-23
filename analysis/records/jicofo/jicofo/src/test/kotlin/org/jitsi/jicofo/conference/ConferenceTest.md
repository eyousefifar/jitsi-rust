---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt
lang: kt
loc: 391
kind: test
priority: 2
target: focus
subsystem: control.conference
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
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"

---
## Purpose

Main conference lifecycle spec: inviting participants over Jingle+colibri2, timeouts, sender limits, muting, and source signaling.

## In the system

Runs a real `JitsiMeetConferenceImpl` inside the [[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/mock/ConferenceHarness.kt]] (mock XMPP with colibri2 and Jingle responders).

## Behavior notes

1. Two MUC members each get a Jingle session-initiate; after session-accept each has 1 audio + 1 video source (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:69-94).
2. Single-participant timeout ends the conference when the last member leaves, unless a transcriber connect is active on the bridge; disabling transcription re-arms the timeout (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:99-138).
3. Transcription below min-participants keeps or tears down the conference depending on whether a transcriber URL is configured (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:140-179).
4. Members who leave before session-accept do not count; the conference ends when all accepted members leave (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:197-222).
5. Sender limits: duplicate/invalid SSRCs throw validation errors; exceeding `max-video-senders`/`max-audio-senders` throws `SenderCountExceededException` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:224-271).
6. Mute permission follows the muter's role (owner/moderator allowed, participant/visitor denied) (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:273-309).
7. Source signaling: adding already-signaled or foreign sources throws; a leaving participant's sources are removed (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:311-378).

## Rust design

This is the top acceptance suite for the ported conference state machine in `crates/focus`. Port the harness first: a fake XMPP endpoint answering colibri2 and Jingle, then port each context as an async test.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: Jingle session-initiate/accept exchanges and colibri2 conference-modify captures in the harness; sender-limit config `jicofo.conference.max-video-senders` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt:225).

## Open questions

none.
