---
id: jitsi-meet:resources/prosody-plugins/mod_end_conference.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_end_conference.lua
lang: lua
loc: 102
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.end-conference
status: done
decision: port
risk: medium
requirements: [R-xs-023, R-xs-007]
touchpoints: ["end_conference message element", "disco#info identity type=end_conference"]
rust_crates: [tracing]
perf_items: 0
tests_to_port: ["tests/prosody/mod_end_conference_spec.js"]
fixtures_needed: ["muc/end-conference/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_features_identity.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Component service that lets a moderator destroy the conference room. The client sends a message stanza with an `end_conference` child to the `endconference.<domain>` component. The component finds the room from the sender's session fields, verifies moderator role, and destroys the room (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:1-7, 48-92).

## In the system

The component loads with option `muc_component` pointing at the conference MUC host and `muc_mapper_domain_base` pointing at the main domain (mod_end_conference.lua:33-43). `mod_jitsi_session.lua` fills the `jitsi_web_query_room` and `jitsi_web_query_prefix` session fields that this module reads (mod_end_conference.lua:56, 64). Room lookup goes through `util.get_room_by_name_and_subdomain`, which maps tenant-prefixed names to MUC JIDs (util.lib.lua:147-161). Discovery: the module fires `jitsi-add-identity` on the main virtual host, which `mod_features_identity.lua` answers by registering disco identity type `end_conference` (mod_end_conference.lua:98-102; mod_features_identity.lua:5-8). The client discovers the component address from that identity (lib-jitsi-meet:modules/xmpp/xmpp.ts:646-650) and sends the message from `ChatRoom.end()` (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2770-2784).

## Behavior notes

1. Legacy host-mode shim: with the old `end_conference_component` option set, the module only loads `features_identity` and does nothing else; it logs a config-migration warning (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:21-27).
2. The handler returns early on stanza type `error` to avoid reply loops (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:51-54).
3. The handler drops the message when the session has no `jitsi_web_query_room`; return `false` makes Prosody send an error reply to the sender (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:56-58).
4. Room resolution uses the tenant prefix plus room name from the URL query, not the stanza `to` (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:63-70).
5. The sender's real JID must map to an occupant of that room; otherwise the request is dropped (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:73-78).
6. The occupant role must be `moderator`; otherwise the request is dropped (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:79-82).
7. On success the module calls `room:destroy(nil, 'The meeting has been terminated')` and returns `true` (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:16, 84-87). The destroy fans out presence unavailable with the reason to all occupants through the MUC layer.
8. A message without the `end_conference` child also returns `false` (jitsi-meet:resources/prosody-plugins/mod_end_conference.lua:90-91).

## Rust design

Port as a small handler on the `xmpp` crate's component service table (R-xs-007, R-xs-023). Types: `EndConferenceHandler { room_resolver: RoomResolver, }` with one method `handle(session: &Session, stanza: &Message) -> Result<(), AuthError>`. The resolver reproduces fact 4: tenant prefix plus room name, keyed the same way as the MUC router's room map. Role and occupant checks map to the MUC occupant store of the `xmpp` crate (R-xs-010). Success triggers `RoomDestroy { reason: Some("The meeting has been terminated") }` in the MUC service, which fans out unavailable presence. Return `false` semantics become the shared `ComponentReject` error that the component router maps to an error stanza (the concrete error condition is Prosody's default; see Open questions).

The `process_host_module` dance (fact 1 shim, lines 98-102) becomes direct registration of the disco identity in the component service descriptor.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one handler invocation per moderator end-conference action, never per packet or per join storm. Room lookup is one map access. The destroy is a rare teardown event.

## Tests and fixtures

Port `tests/prosody/mod_end_conference_spec.js`. It drives a real Prosody and checks that a moderator message destroys the room while a non-moderator message does not. Fixtures under `muc/end-conference/`: a moderator request plus the resulting unavailable-presence with reason, and a non-moderator rejection.

## Open questions

1. Which error stanza Prosody produces for the `false` returns of facts 3, 5, and 6. Resolve when the component-router error semantics of the `xmpp` crate land; capture a rejection in a fixture first. blocked: error stanza for false returns — resolve with the component-router error semantics when the xmpp crate lands; capture a rejection fixture first
2. Whether the reason text of fact 7 reaches clients as destroy reason. Resolve by capturing the unavailable presence in a fixture. blocked: destroy-reason reachability — resolve with a fixture capturing the unavailable presence
