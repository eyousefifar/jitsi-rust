---
id: lib-jitsi-meet:modules/xmpp/RoomMetadata.ts
repo: lib-jitsi-meet
path: modules/xmpp/RoomMetadata.ts
lang: ts
loc: 119
kind: source
priority: 0
target: client
subsystem: client.muc
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["room_metadata@jitsi", "json-message payload in XML", "MUC disco identity"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/JsonMessageExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"

---

## Purpose

Client half of room metadata: it stores the latest metadata object delivered by the room-metadata XMPP component and sends metadata updates for a key as a `<room_metadata>` message (lib-jitsi-meet:modules/xmpp/RoomMetadata.ts:11-14).

## In the system

`ChatRoom` constructs one per room (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:401). `JitsiConference.getMetadataHandler()` exposes it (lib-jitsi-meet:JitsiConference.ts:5408-5410). The component address is discovered once on the connection (`xmpp.roomMetadataComponentAddress`, lib-jitsi-meet:modules/xmpp/xmpp.ts:725-726). Updates arrive on `XMPPEvents.ROOM_METADATA_EVENT`; consumers include breakout rooms and turn credentials via metadata keys (unverified; see Open questions).

## Behavior notes

1. `setMetadata(key, data)` refuses when no component address was discovered, and sends `{key, data}` with a marker field `JITSI_MEET_MUC_TYPE: 'room_metadata'` (RoomMetadata.ts:45-58, 107-118).
2. The wire shape is a `<room_metadata room="<main room jid>" xmlns="http://jitsi.org/jitmeet">` element whose text is the JSON payload, inside a message to the component (RoomMetadata.ts:110-117).
3. `_handleMessages` replaces the local cache only when the incoming `metadata` object differs (`isEqual` deep compare) and emits `ROOM_METADATA_UPDATED` with the whole object; equal payloads are dropped silently (RoomMetadata.ts:90-100).
4. `getMetadata()` returns the whole cached object; there is no per-key getter (RoomMetadata.ts:65-67).
5. `isSupported()` is the presence of the component address (RoomMetadata.ts:72-83).

## Rust design

No port. Server obligation for `crates/xmpp`: a room-metadata component that accepts the element of fact 2 and broadcasts metadata updates of the fact 3 shape to room members. The JSON keys are the contract; the XML wrapper is one element with two attributes. Fixtures gate the component port alongside breakout rooms.

## Performance opportunities

None applies. Metadata updates are rare configuration pushes; the deep `isEqual` (fact 3) runs once per update, not per message tick (docs/10-performance-playbook.md#5).

## Tests and fixtures

No upstream `RoomMetadata.spec.ts` exists in reference/lib-jitsi-meet/modules/xmpp/. Required fixtures, `muc/` set: one `<room_metadata>` update message and one set-message round trip. Same fixture set as the Polls and Lobby records; capture all three from one stock session.

## Open questions

1. Which metadata keys exist and who consumes them (breakout rooms, `turn` credentials, `visitors`): resolve with a grep of the jitsi-meet app repo, which is not in `reference/`; mark unverified until the component source is identified.
2. The serving component name (likely in jitsi-meet Prosody plugins as a muc-breaking variant, unverified). Resolve before the `crates/xmpp` metadata component port.
