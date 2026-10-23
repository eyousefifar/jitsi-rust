---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt
lang: kt
loc: 114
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"

---
## Purpose

Spec for the av_moderation JSON message handler: enable/disable, whitelists, and security filtering.

## In the system

Drives the handler with MUC messages carrying `JsonMessageExtension` payloads.

## Behavior notes

1. `enabled=true` for a media type sets room state and mutes all participants, recording the actor (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt:61-72).
2. Enabling when already enabled does not re-mute (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt:73-78); disabling only flips state (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt:79-83).
3. Whitelists set per media type without touching the enable state (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt:84-89).
4. Messages from other addresses, invalid or unknown JSON, and other rooms are ignored (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt:90-112).

## Rust design

Port as a message handler in `crates/focus` that validates the sender address against the room JID before applying state; reuses the `av_moderation` JSON model.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
