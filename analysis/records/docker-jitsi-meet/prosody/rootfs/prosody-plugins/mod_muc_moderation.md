---
id: docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_muc_moderation.lua
repo: docker-jitsi-meet
path: prosody/rootfs/prosody-plugins/mod_muc_moderation.lua
lang: lua
loc: 242
kind: source
priority: 2
target: shared
subsystem: xmpp.muc.moderation
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-011, R-xs-024]
touchpoints: ["urn:xmpp:message-moderate:0", "urn:xmpp:message-moderate:1", "urn:xmpp:fasten:0", "urn:xmpp:message-retract:0", "urn:xmpp:message-retract:1", "urn:xmpp:occupant-id:0"]
rust_crates: [tokio, quick-xml]
perf_items: 1
tests_to_port: []
fixtures_needed: ["xep0425/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]"
---
## Purpose

XEP-0425 Message Moderation for MUC: a moderator retracts a previously sent message by stanza id. The module validates the actor's role, fetches the original from the MUC log archive, broadcasts a moderation announcement to all occupants, and optionally writes a tombstone back into the archive (docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_muc_moderation.lua:1-242).

## In the system

This is the standard upstream `prosody-modules` implementation vendored into the image. No default config in this repo enables it; deployments turn it on through the `XMPP_MUC_MODULES` env list consumed at the main MUC component (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua:326-328). The Jitsi-specific client flow uses `mod_muc_message_moderation` instead, which is on by default (`ENABLE_MESSAGE_MODERATION`, jitsi-meet.cfg.lua:14, 358-360); this module serves standard-conformant clients.

## Behavior notes

1. Depends on `muc`, opens the `muc_log` archive store, and warns at load when the store lacks the `set` API (no tombstones possible) (docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_muc_moderation.lua:16-25).
2. Disco: the room advertises `urn:xmpp:message-moderate:0` and `:1` features (36-39).
3. Actor resolution: use the actor's current occupant JID; if absent, fall back to the `reserved_nickname` affiliation data to build `room.jid/nick` (51-57).
4. Permission check: role is the occupant's current role, or the default role of the affiliation when offline; anything below `moderator` is rejected with `auth/forbidden` and text "You need a role of at least 'moderator'" (61-65).
5. Original lookup: `muc_log_archive:get(room_node, stanza_id)`, with a `find`-based fallback for archives lacking `get`; missing id maps to `modify/item-not-found`, other failures to `wait/internal-server-error` (69-87).
6. Announcement build (XEP-0425 v0.2 shape): groupchat message from the room bare JID with `apply-to@urn:xmpp:fasten:0` wrapping `moderated@urn:xmpp:message-moderate:0` with `by = actor_nick`; optional `retract@urn:xmpp:message-retract:0` and `reason` text (91-106).
7. The actor's `occupant-id` is attached manually because the normal hook does not run for this message; the moderated occupant's `occupant-id` is copied from the original stanza when present (95-98, 108-111).
8. XEP-0425 v0.3 shape is appended on the same message: `retract@urn:xmpp:message-retract:1` with the stanza id, wrapping `moderated@urn:xmpp:message-moderate:1` and an `occupant-id` child; `reason` attaches at the retract level (115-124).
9. Tombstone: when the archive supports `set` and retraction was requested, build a message that replaces the original in the archive, carrying `moderated` > `retracted@stamp`, optional reason, and both occupant ids (127-148); the write happens after the cancel event and a failed write aborts with `internal-server-error` (166-171).
10. The `muc-moderate-message` event lets other modules cancel or modify the moderation; a truthy return aborts with `wait/internal-server-error` (150-164).
11. Broadcast via `room:broadcast_message(announcement)` after the log line (174-175).
12. Two IQ entry points: `iq-set/bare/urn:xmpp:fasten:0:apply-to` (v0.2, moderate child in the `:0` namespace) and `iq-set/bare/urn:xmpp:message-moderate:1:moderate` (v0.3, retract child required); non-matching children return nil so other fasten types pass through; errors go back as error replies, success as an IQ result (181-235).
13. A `muc-message-is-historic` hook (priority 1) forces the room's own moderation announcements to be stored in history (237-242).

## Rust design

Port into the `xmpp` crate's MUC service (R-xs-024). Types: `ModerateRequest { actor, room, stanza_id, retract: bool, reason: Option<String> }` handled by one `moderate()` function mirroring facts 3-11, shared by both IQ parsers (fact 12). The MUC service needs an archive trait with `get`/`set`/`find` keyed by stanza id (in-memory `HashMap` + optional persistence) and a typed `ModerateMessage` event on the MUC event bus (R-xs-011) for cancellation hooks. Error taxonomy maps directly: `forbidden`, `item-not-found`, `internal-server-error` with the stanza error types from facts 4-5, 9. Both wire generations (v0.2 fasten and v0.3 moderate) must parse and emit, because stock clients use either.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Index archive entries by (room, stanza_id) hash map instead of archive scans | O(1) lookup per moderation | low | Checklist items 1-2 (docs/10-performance-playbook.md#5): upstream falls back to a linear `find` scan when `get` is missing (mod_muc_moderation.lua:72-79); the Rust archive should always support direct keyed get so the fallback path never exists. Gain matters in raids where moderators mass-retract |

## Tests and fixtures

No test files ship in this repo (vendored module). Fixtures `xep0425/`: a captured v0.2 fasten IQ pair, a v0.3 moderate IQ pair, the broadcast announcement, and the archive tombstone; plus a forbidden (non-moderator) case and an item-not-found case. These also satisfy the risk: medium fixture gate.

## Open questions

1. Whether Jitsi web clients in current releases use this module's namespaces or only `mod_muc_message_moderation`'s private IQ; resolve by grepping `lib-jitsi-meet` and `jitsi-meet` react features for `message-moderate` before deciding the M5 scope. resolved: clients speak the standard namespaces: lib-jitsi-meet ChatRoom.ts:1480,1735 use urn:xmpp:message-moderate:1 (send + parse), so current releases use this module's namespaces and the port must implement both generations (see docs/04 section 3)
