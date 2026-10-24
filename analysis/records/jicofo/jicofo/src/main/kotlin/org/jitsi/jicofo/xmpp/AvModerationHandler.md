---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt
lang: kt
loc: 130
kind: source
priority: 1
target: focus
subsystem: control.iq
status: done
decision: port
risk: medium
requirements: [R-fc-008]
touchpoints: ["`json-message` (`http://jitsi.org/jitmeet`)"]
rust_crates: [tokio, tracing, serde_json]
perf_items: 1
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt"
fixtures_needed: ["json-message/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/JsonMessage.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/test/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandlerTest.kt]]"

---
## Purpose

`AvModerationHandler` receives `av_moderation` JSON messages from the Prosody component and applies them to the room: whitelist updates and enable/disable. Enabling a media type mutes every non-actor participant (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt:32-35, 100-110).

## In the system

`XmppServices` constructs it on the client connection (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppServices.kt:108). It listens for NORMAL messages and tracks the component address from `XmppProvider` component discovery (`type == "av_moderation"`, jicofo:.../AvModerationHandler.kt:44-47, 115-125). Per-conference state lives in `ChatRoomImpl` (`setAvModerationEnabled`/`Whitelist`, jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt:353-365); enforcement is `conference.muteAllParticipants` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:1852).

## Behavior notes

1. Messages from any sender other than the discovered `av_moderation` component address are dropped (jicofo:.../AvModerationHandler.kt:56-58, 116-124).
2. The payload must be a `JsonMessageExtension` wrapping an `AvModerationMessage`; parse failures are logged and dropped (jicofo:.../AvModerationHandler.kt:60-75).
3. Room resolution: parse `message.room` as an entity-bare JID, look up the conference, require its chat room; any failure logs and drops (jicofo:.../AvModerationHandler.kt:77-90).
4. Work is queued per room via `chatRoom.queueXmppTask` (single per-room task queue, jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt:805), so ordering per room is serial (jicofo:.../AvModerationHandler.kt:92).
5. Whitelists apply per media type before the enable flag (jicofo:.../AvModerationHandler.kt:95-99).
6. Mute-all fires only on the `disabled -> enabled` edge, and the actor (from the message) is exempt; an empty actor string becomes a JID (jicofo:.../AvModerationHandler.kt:100-110).
7. `shutdown` removes the stanza listener (jicofo:.../AvModerationHandler.kt:127-129). Debug state exposes only the component address (jicofo:.../AvModerationHandler.kt:50-53).

## Rust design

One task per client connection subscribed to normal messages from the component address. Room lookup through the conference registry, then an ordered per-room command channel (mirrors fact 4). State: `HashMap<(room, MediaType), AvModerationState>` in `ChatRoomImpl`'s port, written by commands. The enable-edge mute-all calls the conference actor (fact 6); keep the edge detection exact to avoid double mute storms on repeated enable messages. `AvModerationMessage` parsing belongs in `crates/protocol` with `serde_json`, rejecting non-`av_moderation` types like fact 2.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Parse the JSON payload once into a typed struct; skip `toXML`-style debug logging unless enabled | One parse per message, no wasted serialization | low | Checklist item 1: message rate is per room event, low, but a mute-all storm after enable fans out to N mute IQs (fact 6); keep the handler cheap |

No section 2/3 techniques apply (control plane).

## Tests and fixtures

Port `AvModerationHandlerTest.kt` (address filter, whitelist apply, enable edge mute-all). Fixtures (`json-message/`): an `av_moderation` JSON message with whitelists and enabled=true, and its mute-all side effects. Risk medium.

## Open questions

1. Whether the component resends full whitelists on every change or only deltas; upstream applies whatever arrives (fact 5). Resolve against the Prosody `mod_av_moderation` source in the xmpp crate work. resolved: the component side is documented by the corpus mod_av_moderation record (jitsi-meet prosody plugins); upstream applies whatever arrives (fact 5) — parity keeps the lenient apply
