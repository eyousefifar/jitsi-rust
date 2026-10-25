---
id: jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_room_metadata_component.lua
lang: lua
loc: 597
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.room-metadata
status: done
decision: port
risk: medium
requirements: [R-xs-007, R-xs-010, R-xs-011, R-xs-023]
touchpoints: ["room_metadata message (http://jitsi.org/jitmeet)", "json-message metadata payloads", "disco#info identity type=room_metadata", "urn:xmpp:extdisco:1/2 IQ gets", "MUC self-presence status 110", "startmuted presence child (http://jitsi.org/jitmeet/start-muted)"]
rust_crates: [tokio, serde_json, quick-xml, tracing]
perf_items: 1
tests_to_port: ["tests/prosody/mod_room_metadata_component_spec.js"]
fixtures_needed: ["muc/room-metadata/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/RoomMetadata.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

A per-room key-value metadata store on a dedicated component. Clients write keys through moderated messages; the component holds the table on the room, broadcasts the whole table as a `json-message` on every change, pushes it to each joiner before the joiner's own self-presence, and gives jicofo extra fields that regular clients never see (jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua:1-53).

## In the system

The client half is `lib-jitsi-meet:modules/xmpp/RoomMetadata.ts`, which parses the `{metadata}` payload and writes keys back (RoomMetadata.ts:12-93). Producers that change metadata internally and fire `room-metadata-changed` include `mod_av_moderation_component` (`startMuted`), `mod_muc_lobby_rooms.lua:301,557`, `mod_audio_translation_component.lua:400`, and `mod_fmuc.lua:819`. `mod_audio_translation_component.lua:615` and `mod_fmuc.lua:889` consume `jitsi-metadata-updated`. The component registers the disco identity type `room_metadata` on the main VirtualHost (584-588). TURN credential data comes from the `external_services` dependency (79-80).

## Behavior notes

1. Update requests arrive as `message/host` carrying `<room_metadata xmlns='http://jitsi.org/jitmeet'>` with JSON `{key, data}` and a `room` attribute on the child, rewritten through `room_jid_match_rewrite`. Error-type stanzas, empty text, a missing room or occupant, invalid JSON, a non-string key, or a nil key or data each stop processing (jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua:273-331).
2. Authorization is three-step: fire `jitsi-metadata-allow-moderation` on the main VirtualHost; `false` denies, any other non-nil result allows with the returned value replacing the data; `nil` falls through to the default check that the occupant role is `moderator` (333-353).
3. Sixteen server-controlled keys are blocked for client writes by default, plus keys added by any module through the shared `/*/room_metadata/blocked_keys` table (103-127, 355-359).
4. A write applies only when the value differs (`table_equals`); the module then stores it, broadcasts, and fires `jitsi-metadata-updated` on the main MUC module with the actor and key (361-370).
5. `broadcastMetadata` builds one sanitized client JSON and sends it per occupant (167-178). The sanitized copy strips `transcription.httpHeaders`, which may carry secrets such as a custom transcription API key (151-165).
6. Admin occupants (jicofo) get the full metadata plus `participants` and `moderators` from `room._data`, the `audioTranslationRequests` map from `room._data`, and any fields contributed by the `jitsi-room-metadata-admin-extra` event (180-223). Regular occupants may also receive `services`, the XEP-0215 TURN credential list, when the push is an initial one (228-243).
7. The outgoing stanza is a message from the component host with a `json-message` child carrying the internal room JID rewritten for multidomain (249-254).
8. Room state initializes on `muc-room-created` at priority -1 on both the main and breakout MUC components: `room.jitsiMetadata = {}` and `room.sent_initial_metadata = {}`; health-check rooms skip (259-271, 387, 481-503).
9. Internal changes arrive as `room-metadata-changed` on the MUC host; the handler logs the payload with transcription headers redacted to `***` and broadcasts (390-409).
10. Legacy shim: a moderator presence carrying `<startmuted xmlns='http://jitsi.org/jitmeet/start-muted'>` writes `jitsiMetadata.startMuted.audio/video` and fires `room-metadata-changed` when a value changed (413-450). This is the same field the av-moderation record manages.
11. On occupant leave the module clears the joiner's `sent_initial_metadata` entry so a reconnecting admin gets metadata again (453-461).
12. Initial delivery: a `stanzas/out` filter at priority -3 (after domain mapper at 0, allowners at -1, permissions at -2) watches for the self-presence with MUC status 110, resolves the room, marks `sent_initial_metadata[bare_jid]`, and sends the metadata with TURN services before the presence goes out (536-582). The occupant lookup scans the room's occupant list by bare JID (557-567).
13. Optional `extdisco_occpuant_check` (default false; a TODO says flip once mobile clients update) hooks the four extdisco:1 and extdisco:2 IQ gets at priority 100 and replies `auth/forbidden` unless the sender is an occupant of the session's room (101, 507-533, 590-596).
14. The `FORM_KEY muc#roominfo_jitsimetadata` constant is defined at line 84 but never used in this file (unverified whether another module reads it).

## Rust design

Port as an `xmpp` crate component service (R-xs-007, R-xs-023). Types: `RoomMetadata { map: HashMap<String, serde_json::Value>, sent_initial: HashSet<BareJid> }` on room state, a `MetadataUpdate { key, data, actor }` command, and `MetadataView::Admin | Client` builders that encode the exact payload split of facts 5 and 6. The authorization chain of fact 2 becomes one async gate: typed `MetadataModerationCheck` subscribers (deny, allow-with-replacement, abstain) then the role check. The initial push of fact 12 becomes a pre-send hook on the self-presence path, emitting metadata before the 110 presence, with TURN services included once per bare JID.

The 110-presence filter priority chain (fact 12) matters for ordering: metadata must precede the presence the client treats as "joined", and after the permissions stamp. Keep the priority numbers as explicit stage ordering in the port. Blocked keys become one set with the same defaults plus a runtime-extension registry replacing `module:shared`.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Encode the client-safe and admin metadata JSON once per change and reuse the bytes for all occupants, keeping only per-recipient addressing per send | Removes N-1 JSON encodes per broadcast; at 100+ occupants a metadata change currently encodes once but admin recipients rebuild per send | low | Checklist (docs/10-performance-playbook.md#5) items 1-2: metadata broadcasts fan out per occupant on every write (fact 4), and the docs/10 gate M5 join storm turns each metadata write into a broadcast. Upstream already hoists the client JSON (fact 5); the port applies the same rule to the admin path |

## Tests and fixtures

Port `tests/prosody/mod_room_metadata_component_spec.js` (jitsi-meet:tests/prosody/mod_room_metadata_component_spec.js). Fixtures under `muc/room-metadata/`: a moderator write plus broadcast, a non-moderator denial, a blocked-key rejection, the initial push carrying `services`, the jicofo admin payload with `participants` and `moderators`, a `transcription.httpHeaders` redaction in logs and client payloads, and the legacy startmuted shim.

## Open questions

1. Who consumes `muc#roominfo_jitsimetadata` (fact 14). Resolve by grepping the clones for the form key; if nothing does, drop the constant in the port and note it. resolved: muc#roominfo_jitsimetadata IS consumed: jigasi TranscriptionGatewaySession.java reads it (grep) — keep the form key
2. The exact client behavior when the initial metadata push races the 110 presence on lossy WebSocket reconnects. Resolve with a reconnect fixture against RoomMetadata.ts. blocked: metadata-vs-110 race on reconnect — needs a reconnect fixture against RoomMetadata.ts
