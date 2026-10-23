---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt
lang: kt
loc: 179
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
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"

---
## Purpose

Spec for the invite flow: building the initial Jingle offer and source map for a new participant.

## In the system

Constructs `ParticipantInviteRunnable` against a mocked session manager and captures the jingle contents and sources it sends.

## Behavior notes

1. The offer contains an audio content always and a video content iff the participant advertises video (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt:144-152).
2. Signaled sources include audio for everyone and video iff supported (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt:154-161).
3. Simulcast (Sim) groups are stripped from the sources sent to the client, but RTX (Fid) groups are retained; a participant without video gets no groups (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt:163-175).

## Rust design

Port as a pure function over `ConferenceSourceMap -> (Vec<Content>, ConferenceSourceMap)` in `crates/focus`; the Sim-strip/Fid-keep rule is wire behavior lib-jitsi-meet depends on.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the p1/p2 source map with Sim + 3 Fid groups (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt:55-79).

## Open questions

none.
