---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt
lang: kt
loc: 194
kind: test
priority: 2
target: focus
subsystem: control.jingle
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

End-to-end spec for client-initiated Jingle ICE restart through colibri2.

## In the system

Sends `session-info` ice-restart through the harness and inspects colibri2 requests and transport-info relays.

## Behavior notes

1. A valid ICE restart: accepted, forwarded to the bridge as a colibri2 transport update, and the bridge's rotated transport is relayed to the client in a transport-info without ending the Jingle session (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt:95-118).
2. A stale bridge-session id is rejected `item-not-found`, the bridge is not contacted, and nothing is signaled (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt:120-133).
3. With the feature disabled the request is rejected `feature-not-implemented` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt:135-147).
4. Repeated requests are rate-limited; only the first reaches the bridge (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt:149-174).
5. A session-info without the ice-restart flag triggers nothing (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt:176-193).

## Rust design

Port as part of the `crates/focus` Jingle handler: ice-restart flag parsing, per-session rate limit, and colibri2 transport rotation relay.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: session-info with ice-restart flag and the colibri2 transport rotation; pairs with the generation tagging in [[jicofo:jicofo-selector/src/test/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManagerTest.kt]].

## Open questions

none.
