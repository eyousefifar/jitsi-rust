---
id: jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_filter_messages.lua
lang: lua
loc: 143
kind: source
priority: 1
target: xmpp
subsystem: xmpp.filter.messages
status: done
decision: port
risk: medium
requirements: [R-xs-024, R-xs-011]
touchpoints: ["message body filter", "cancel/not-allowed error", "room metadata permissions (groupChatRestricted, privateChatRestricted)"]
rust_crates: [tracing]
perf_items: 0
tests_to_port: ["tests/prosody/mod_filter_messages_spec.js"]
fixtures_needed: ["muc/filters/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_direct_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

MUC message filter for restricted chat. The room metadata carries two flags, `permissions.groupChatRestricted` and `permissions.privateChatRestricted`. When a flag is on, the sender needs the matching JWT feature (`send-groupchat` or `send-private-message`) to send a message with a body. Blocked messages get `cancel/not-allowed` (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:1-25, 47-51).

## In the system

The module loads on the MUC component and hooks four routes: `message/bare` for room group chat, `jitsi-visitor-groupchat-pre-route` for visitor group chat, `muc-private-message` for in-room private messages, and `jitsi-visitor-private-message-pre-route` for visitor-forwarded private messages (mod_filter_messages.lua:140-143). `mod_visitors.lua` fires the two visitor events before routing to the main node. The flags live in `room.jitsiMetadata.permissions`, which the room metadata component maintains from authorized client updates (mod_room_metadata_component.lua:4-23). The client hides the input from restricted users based on the same metadata (jitsi-meet:react/features/chat/reducer.ts; `unverified` — react-side file, not in reference/). A message to a real account JID bypasses this module; `mod_filter_direct_messages.lua` blocks that route at the host.

## Behavior notes

1. Messages without a `body` element pass unchecked. Lobby notices, polls, and json-messages are unaffected (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:69-71, 99-101, 123-127).
2. The block rule is `room.jitsiMetadata.permissions[restriction]` truthy AND `not is_feature_allowed(feature, session.jitsi_meet_context_features)` (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:47-51). The two-argument call means a session with no token features at all is always blocked while a restriction is on (util.lib.lua:295-302; header comment lines 18-22).
3. Group chat resolves the room from `stanza.attr.to` directly; the stanza has passed the domain mapper, so the node is the real `[tenant]name` form (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:74-76).
4. A blocked group message gets the reply `Sending group messages not allowed` and the handler returns `true` to stop routing (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:82-87).
5. The visitor reply path sends the error itself with `skipMapping = true` for s2s sessions so the visitor domain mapper does not rewrite it (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:55-62).
6. Visitor private messages resolve the room from the bare `to` (an occupant JID) and reject with `Sending private messages not allowed` (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:94-114).
7. In-room private messages fire after the MUC validated sender and recipient. The MUC has rewritten `from` to the sender's occupant JID, so the error reply goes to that occupant address; the handler returns `false`, and the module sends the error itself because the MUC sends none in that case (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:117-137).
8. A missing room logs a warning and lets the message pass (jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua:77-80).

## Rust design

Port as the MUC-side stage of the message filter chain (R-xs-024, R-xs-011). Types: `ChatRestrictions { group_restricted: bool, private_restricted: bool }` read from the room's typed `RoomMetadata` port (the `mod_room_metadata_component.lua` record owns that type), and `MessageFilter::check(room: &Room, session: &Session, kind: ChatKind) -> Option<StanzaError>` with `ChatKind::{Group, Private}`. The four hooks collapse into two call sites on the MUC router (group pre-route, private pre-delivery) plus the visitor pre-route shim, which the visitors port calls before forwarding.

Error text and conditions stay verbatim for conformance (facts 4-7). The `skipMapping` flag becomes an explicit `ErrorRoute::S2s` variant in the reply builder.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one metadata table read and one feature map read per message with a body. Both are in-memory lookups on an event that also carries full XML parsing; the port attaches this check to the same parsed-stanza pass so no extra allocation happens.

## Tests and fixtures

Port `tests/prosody/mod_filter_messages_spec.js`. Fixtures under `muc/filters/`: a blocked group message with the not-allowed reply, an allowed one with the feature, a blocked and allowed private message, a no-body pass-through, and a visitor-route rejection.

## Open questions

1. Which upstream writer sets `jitsiMetadata.permissions` (the metadata component validates updates; the exact client command shape needs the `mod_room_metadata_component.lua` record). Resolve there. resolved: the metadata component validates and publishes jitsiMetadata.permissions — documented by the mod_room_metadata_component record (corpus complete)
