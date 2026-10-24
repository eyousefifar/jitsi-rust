---
id: jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/MediaType.kt
repo: jicofo
path: jicofo-common/src/main/kotlin/org/jitsi/jicofo/MediaType.kt
lang: kt
loc: 24
kind: source
priority: 2
target: focus
subsystem: focus.model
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
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
---
## Purpose

A three-value enum for media kind: `AUDIO`, `VIDEO`, `DESKTOP` (jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/MediaType.kt:20-24). Note the file has no other code.

## In the system

Used by the mute and AV-moderation path: `MuteIqHandler` (jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt:21), `JitsiMeetConference(Impl)` (jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:25), `JsonMessage` (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt:29), and `ChatRoom`/`ChatRoomImpl` (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt:21).

## Behavior notes

1. The only behavior is the value set. `DESKTOP` exists here and has no counterpart in `org.jitsi.utils.MediaType`, which the source-signaling types use instead (jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/Source.kt:19 imports `org.jitsi.utils.MediaType`).
2. Two distinct media-type enums therefore coexist in jicofo: this one for mute/moderation/colibri content names, `org.jitsi.utils.MediaType` for source signaling (unverified beyond the imports greps at Source.kt:19, SsrcGroup.kt:20, ConferenceSourceMap.kt:20).

## Rust design

One enum in `crates/focus` (or `crates/protocol` if colibri2 content names need it): `enum MediaType { Audio, Video, Desktop }`. Derive `Copy`, `Eq`, `Hash`, `Serialize`/`Deserialize` with the lowercase wire names used by `JsonMessage` (verify the exact serialization form when porting that record). Keep the second, source-signaling media type separate so fact 2 stays true.

## Performance opportunities

none applies. A three-value enum; no data path.

## Tests and fixtures

`tests_to_port` is empty: no dedicated upstream test exists for this file. It is exercised by `MuteIqHandlerTest.kt`, `AvModerationHandlerTest.kt`, and `JsonMessageTest.kt`, whose records own the porting. decision: port stands on the enum's direct use in the mute/moderation wire path.

## Open questions

1. The exact string form `JsonMessage` serializes this enum to (resolve when porting `JsonMessage.kt`). resolved: Jackson default name() serialization (no custom serializer on the enum in the clone); pin with the JsonMessage fixtures
