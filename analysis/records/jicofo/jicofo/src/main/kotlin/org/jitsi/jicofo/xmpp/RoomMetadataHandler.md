---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt
lang: kt
loc: 101
kind: source
priority: 1
target: focus
subsystem: control.iq
status: done
decision: port
risk: low
requirements: [R-fc-002]
touchpoints: ["`json-message` (`http://jitsi.org/jitmeet`)"]
rust_crates: [tokio, tracing, serde_json]
perf_items: 0
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt"
fixtures_needed: ["json-message/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandlerTest.kt]]"

---
## Purpose

`RoomMetadataHandler` receives `room_metadata` JSON messages from the Prosody component and stores them on the room's chat room (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt:31-34, 50-72). Room metadata carries transcription/translation language policy read elsewhere.

## In the system

`XmppServices` constructs it on the client connection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:109). Structure mirrors `AvModerationHandler`: NORMAL-message listener plus component discovery filter (`type == "room_metadata"`, jicofo:.../RoomMetadataHandler.kt:38-43, 86-96). Storage is `ChatRoomImpl.setRoomMetadata` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt:453-459), which publishes presence and queues the room update.

## Behavior notes

1. Messages from any sender other than the discovered `room_metadata` component address are dropped (jicofo:.../RoomMetadataHandler.kt:74-77, 87-95).
2. The payload must be a `JsonMessageExtension` whose `room` attribute parses as a bare JID and whose JSON type is `room_metadata`; failures log at info and drop (jicofo:.../RoomMetadataHandler.kt:50-69).
3. Unknown conferences and missing chat rooms drop the message (jicofo:.../RoomMetadataHandler.kt:59-64).
4. Delivery is `chatRoom.setRoomMetadata(roomMetadata)`; no mute side effects, no queuing in this handler (jicofo:.../RoomMetadataHandler.kt:71).
5. `shutdown` removes the listener (jicofo:.../RoomMetadataHandler.kt:98-100). Debug state exposes the component address (jicofo:.../RoomMetadataHandler.kt:45-48).

## Rust design

Same shape as the AvModerationHandler port: one listener task filtered by the discovered component address, room lookup in the conference registry, then a typed command into the room's actor that stores metadata and refreshes presence. `RoomMetadata` typed struct in `crates/protocol` (serde). Reuse the shared component-address tracking utility across the two handlers.

## Performance opportunities

None applies. Low-rate component messages; one JSON parse and one map write per message.

## Tests and fixtures

Port `RoomMetadataHandlerTest.kt`. Fixtures (`json-message/`): a `room_metadata` message with language fields, and an invalid-type message that must be dropped. Low risk.

## Open questions

none.
