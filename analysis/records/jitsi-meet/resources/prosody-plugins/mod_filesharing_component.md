---
id: jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_filesharing_component.lua
lang: lua
loc: 245
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.file-sharing
status: done
decision: port
risk: medium
requirements: [R-xs-023, R-xs-007, R-xs-011]
touchpoints: ["file-sharing message element (http://jitsi.org/jitmeet)", "json-message (http://jitsi.org/jitmeet)", "disco#info identity type=file-sharing", "nick (http://jabber.org/protocol/nick)"]
rust_crates: [tokio, serde_json, tracing]
perf_items: 0
tests_to_port: ["tests/prosody/mod_filesharing_component_spec.js"]
fixtures_needed: ["muc/filesharing/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_features_identity.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/FileSharing.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
---
## Purpose

Component service for shared conference files. Clients send `file-sharing` message commands of type `add` or `remove`. The component stores the file list on the room and broadcasts add, remove, and full-list updates as `json-message` payloads (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:1-31, 34-157).

## In the system

The component binds with `muc_component` and `muc_mapper_domain_base` options like the other Jitsi components (mod_filesharing_component.lua:21-31). `mod_jitsi_session.lua` fills the query-room session fields the handler reads (lines 42-53). Room lookup and occupant checks go through `util.get_room_by_name_and_subdomain` (util.lib.lua:147-161). Feature gating uses `util.is_feature_allowed` with the session's JWT `context.features` (util.lib.lua:295-302). The add-identity event registers disco identity type `file-sharing` on the main host (mod_filesharing_component.lua:167-170), which the client maps to the component address (lib-jitsi-meet:modules/xmpp/xmpp.ts:23, and the identity loop of xmpp.ts:640-660). The client half is `lib-jitsi-meet:modules/xmpp/FileSharing.ts`, which sends add and remove messages and handles `list`, `add`, and `remove` events (FileSharing.ts:77-166). Consumers of the internal events: `mod_visitors.lua` listens to `jitsi-filesharing-updated` (mod_visitors.lua:608) and `mod_fmuc.lua` re-fires add and remove into the main domain on visitor flows (mod_fmuc.lua:859, 864).

## Behavior notes

1. Commands ride message stanzas with a `file-sharing` child in namespace `http://jitsi.org/jitmeet`; a stanza without that child, an error stanza, or a session without `jitsi_web_query_room` is rejected (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:37-50).
2. The sender must be an occupant of the query room; otherwise the command is dropped (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:60-67).
3. Feature gate: `file-upload` must be `true` in `session.jitsi_meet_context_features`; when the JWT carries no features, the sender must be a room `owner`. A failure returns `auth/forbidden` to the sender (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:69-75; util.lib.lua:295-302).
4. `add` decodes a JSON body; decode failure or a missing `fileId` rejects the command (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:77-88).
5. `add` overwrites the author fields from server state to stop spoofing: `authorParticipantId` from the occupant nick resource, `authorParticipantJid` from the real JID, `authorParticipantName` from the occupant presence `nick` element or `anonymous`, and `conferenceFullName` from the rewritten room JID (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:90-100).
6. `add` fires `jitsi-filesharing-add` then `jitsi-filesharing-updated` on the main virtual host context (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:102-108). The `updated` event feeds `mod_visitors.lua` vnode bookkeeping.
7. `remove` reads `fileId` from the child attribute, not the body; a missing `fileId` returns `true` with no action (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:111-125). An unknown type returns `false` (line 126-129).
8. Storage: `room.jitsi_shared_files` is a keyed map `fileId -> file object` on the room object (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:174-178, 215).
9. The add and remove handlers on the main host broadcast one cloned stanza per occupant, skipping server admins and the actor. On a visitor prosody they send only to occupants with role `visitor` (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:194-206, 231-243).
10. On `muc-occupant-joined` (priority -10, after allowners) the component sends the new occupant the full list as `{type: 'file-sharing', event: 'list', files}` in a `json-message` child. Health-check rooms, admins, and empty rooms get nothing (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:133-157, 159-162).
11. The component is visitor-prosody aware through the `main_domain` option; only a visitor prosody sets it (jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua:16-19).

## Rust design

Port as an `xmpp` crate component service (R-xs-007, R-xs-023) plus a MUC hook consumer (R-xs-011). Types: `FileEntry` (a `serde_json::Value` plus typed `file_id: String`, author fields, `conference_full_name`) and `SharedFiles { map: BTreeMap<String, FileEntry> }` stored per room in the MUC room state. The component handler validates facts 1 to 5 and emits typed events `FilesharingAdd { room, entry, actor }` and `FilesharingRemove { room, id, actor }` on the internal event bus. Two subscribers serve them: the store-broadcast task (facts 8-9) and the visitors vnode updater (fact 6 port of `mod_visitors.lua`). Broadcast serialization builds the exact `json-message` payloads of facts 9-10 with `serde_json`.

Keep the actor-field overwrite of fact 5 as a mandatory server-side step; the client-supplied author fields are never trusted. Keep the broadcast filter (admins and actor excluded, visitors only on a visitor prosody) in a shared fan-out helper used by both add and remove.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one JSON encode and N per-occupant sends per file action, plus one list encode per join. File actions are rare and joins already fan out per occupant in the MUC layer. The list encode at 100+ participants is one small JSON document.

## Tests and fixtures

Port `tests/prosody/mod_filesharing_component_spec.js`. Fixtures under `muc/filesharing/`: an add command with the broadcast, a remove with the broadcast, the join-time list message, a forbidden reply for a sender without the `file-upload` feature, and the author-field overwrite case.

## Open questions

1. Whether `fileId` uniqueness is enforced anywhere upstream (the store overwrites silently, fact 8). Resolve with the FileSharing.ts record and a fixture that adds the same id twice. blocked: fileId-uniqueness client dependence — resolve with the FileSharing.ts record and a same-id-twice fixture
2. What error stanza the `false` returns of facts 1, 2, 4, and 7 produce. Resolve with the component-router error semantics when the `xmpp` crate lands. blocked: error stanza for false returns — resolve with the component-router error semantics (xmpp crate)
