---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt
lang: kt
loc: 145
kind: test
priority: 2
target: focus
subsystem: control.iq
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"

---
## Purpose

Spec for audio and video mute IQ handling: validation, notification, and error mapping.

## In the system

Drives `MuteIqHandler` and `VideoMuteIqHandler` with scripted conference mute results.

## Behavior notes

1. Missing jid or missing mute field is `bad_request`; an unknown conference is `item_not_found` (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt:77-91).
2. A successful remote mute returns a result and sends a mute IQ notification to the mutee carrying the actor (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt:92-103).
3. A self-mute sends no notification (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt:104-110).
4. `NOT_ALLOWED` maps to `not_allowed` and `ERROR` to `internal_server_error` in the IQ response (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt:111-128).
5. Video mute routes through `VideoMuteIqHandler` to `handleMuteRequest(video=true)` and notifies the mutee (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandlerTest.kt:129-143).

## Rust design

Port as IQ handlers in `crates/focus` over the mute IQ family in `crates/protocol` (docs/04 mute elements). Error-condition mapping is wire behavior.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

decision: port. decision: port. Vectors: the request/response pairs above; the mute IQ carries jid, mute flag, and actor.

## Open questions

none.
