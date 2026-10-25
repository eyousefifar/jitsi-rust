---
id: jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt
repo: jicofo
path: jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt
lang: kt
loc: 95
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
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"

---
## Purpose

Spec for room_metadata MUC message handling: apply to the room's chat room, ignore bad senders/rooms/payloads.

## In the system

Companion to the av_moderation handler; captures `setRoomMetadata` calls.

## Behavior notes

1. A valid message applies visitors.live, participantsSoftLimit, and moderators to the room (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt:60-74).
2. Messages from other addresses, without a room attribute, for unknown rooms, or with invalid/foreign JSON are ignored (jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt:75-93).
1. Structure (citation-gate pass, grep-verified): the file declares `RoomMetadataHandlerTest` (RoomMetadataHandlerTest.kt:31).

## Rust design

Port alongside the av_moderation handler with a shared sender/room validation helper in `crates/focus`.

## Performance opportunities

None applies. Test-only code; runs at unit-test time, not on a data path.

## Tests and fixtures

`tests_to_port` is empty because this file is itself the test; that is the written reason per docs/11 rule 3.1.2.

## Open questions

none.
