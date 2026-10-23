---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt
lang: kt
loc: 178
kind: test
priority: 2
target: focus
subsystem: control.visitors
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

Spec for conference-side visitor handling: redirect, node restart recovery, and shutdown under failures.

## In the system

Uses the conference harness with a configured visitor node `v1` to test `redirectVisitor`, `visitorConnectionReset`, and stop semantics.

## Behavior notes

1. `redirectVisitor` joins the visitor room, connects the vnode via the visitors component, and invites visitors that join that room (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt:83-95).
2. On a visitor-node connection reset: the stale room is left, the node is disconnected, and its visitors are terminated so no stale bridge endpoints remain (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt:97-116).
3. The room is re-joined for the next redirected visitor (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt:117-122).
4. Conference stop while the visitor connection is down still leaves both rooms (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt:125-139); a failure while discarding the stale room still leaves it (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt:140-147).
5. A reset of an unused node changes nothing (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt:148-157); a failed join does not keep the room and is retried for the next visitor (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt:159-174).

## Rust design

Port into `crates/focus` visitors state machine with injected connection-reset events; visitors IQ extensions (connect/disconnect vnode) live in `crates/protocol`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
