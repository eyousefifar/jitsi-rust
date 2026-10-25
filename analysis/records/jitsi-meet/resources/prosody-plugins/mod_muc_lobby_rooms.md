---
id: jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_lobby_rooms.lua
lang: lua
loc: 754
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.lobby
status: done
decision: port
risk: high
requirements: [R-xs-010, R-xs-011, R-xs-012, R-xs-020]
touchpoints: ["muc#roomconfig_membersonly", "MUC 407 registration-required with lobbyroom", "MUC#user invite", "json-message (http://jitsi.org/jitmeet) lobby-notify", "disco#info identity type=lobbyrooms", "http://jitsi.org/protocol/lobbyrooms#displayname_required", "create-lobby-room / destroy-lobby-room events"]
rust_crates: [tokio, serde_json, tracing]
perf_items: 2
tests_to_port: ["tests/prosody/mod_muc_lobby_rooms_spec.js"]
fixtures_needed: ["muc/lobby/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_jiconop.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/Lobby.js]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/lobby/Lobby.java]]"
  - "[[jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_flip.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_wait_for_host.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_password_check.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_password_whitelist.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_reservations.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_destroy.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Implements the Jitsi lobby: a waiting room paired with a members-only main room. Non-members that join the main room are rejected with a 407 error carrying the lobby room JID; they wait in the lobby MUC, where only moderators see them, and are admitted with a mediated invite or denied with a kick. Lobby enable and disable, admissions, and denials are announced to the main room as `lobby-notify` json-messages (jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua:1-34).

## In the system

It loads on the main VirtualHost and wires a dedicated `lobby.` MUC component (`lobby_muc` and `main_muc` options, mod_muc_lobby_rooms.lua:97-106, 511-527, 529-698). The client half is `lib-jitsi-meet:modules/xmpp/Lobby.js` (see that record): the 407 redirect and `muc#roominfo_lobbyroom` disco field are its entry points (Lobby record; this module's disco hook at mod_muc_lobby_rooms.lua:571-581). jigasi joins the lobby when its main-room join fails: `JvbConference` reads `lobbyroomjid` from the error payload and constructs `Lobby` (jigasi:src/main/java/org/jitsi/jigasi/JvbConference.java:1206-1224). jicofo's conference core disables visitor handling once a lobby is enabled (jicofo:src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:2012-2018), and the visitors surface lives in `VisitorsManager` (see that record). Backend creators fire the global `create-lobby-room` event: `mod_muc_wait_for_host` through `mod_persistent_lobby` (mod_muc_wait_for_host.lua:99; mod_persistent_lobby.lua:174). `mod_muc_breakout_rooms` inherits the lobbyroom field for breakout rooms (mod_muc_breakout_rooms.lua:679-686). `mod_muc_flip` kicks flip victims out of the lobby room through the same MUC service handle (mod_muc_flip.lua:147-157).

## Behavior notes

1. Enabling lobby is the `muc#roomconfig_membersonly` config submit: it creates the paired persistent lobby room, sets `room._data.lobbyroom`, fires `jitsi-lobby-enabled`, adds the 104 status code, and broadcasts `lobby-notify` `LOBBY-ENABLED true`; disabling destroys the paired room and announces false (mod_muc_lobby_rooms.lua:534-564). Focus-actor config submits skip this path (mod_muc_lobby_rooms.lua:536-538).
2. The lobby room is persistent and linked through `new_room.main_room_jid`; disable destroys it after clearing persistence, resets metadata `lobbyEnabled`, and fires `room-metadata-changed` (mod_muc_lobby_rooms.lua:267-308).
3. The join gate (`muc-occupant-pre-join`, priority -4, above the members-only default of -5) passes healthcheck rooms, non-members-only rooms, and the focus nick (mod_muc_lobby_rooms.lua:583-588, 656).
4. Whitelisted domains or bare JIDs (`muc_lobby_whitelist`) and senders with the correct room password are granted `member` affiliation and join directly (mod_muc_lobby_rooms.lua:598-619).
5. A pre-approved (member or above) joiner into a password room gets the room password injected into its join so the MUC accepts it (mod_muc_lobby_rooms.lua:620-626).
6. A joiner with no display name gets `modify/not-acceptable` with code 406 and `<displayname-required lobby='true'/>` unless `lobby_skip_display_name_check` is set (mod_muc_lobby_rooms.lua:628-637).
7. A joiner with no affiliation gets `auth/registration-required` with code 407, an optional custom reason element (`lobby_extra_reason`), and `<lobbyroom>` in both the jitmeet namespace and the RFC-violating un-namespaced form kept for old mobile and jigasi clients (mod_muc_lobby_rooms.lua:639-655).
8. Admissions are mediated invites: the overridden `handle_message_to_room` loops over every `<invite/>` in one message and routes each as a room-mediated invite with the password filtered out of the forwarded payload (mod_muc_lobby_rooms.lua:374-441).
9. On `muc-invite` to the main room, an invitee waiting in the paired lobby produces a `LOBBY-ACCESS-GRANTED` json-message to the room; lobby kicks with status 307 produce `LOBBY-ACCESS-DENIED` (mod_muc_lobby_rooms.lua:499-508, 658-677, 148-168).
10. The affiliation override delegates lobby affiliations to the main room, so main-room owners are lobby owners (mod_muc_lobby_rooms.lua:477-497).
11. The outbound filter (priority -1, after domain mapping) hides lobby presence and messages between waiting participants: lobby-domain presence passes only to owners, unavailable presence passes, self-presence passes; lobby messages pass only when sender or recipient is an owner; lobby disco#info passes (mod_muc_lobby_rooms.lua:170-260).
12. The module overrides `handle_admin_query_set_command` to process multiple `<item/>` elements per IQ, ported from Prosody 12, including nick reservation through `reserved_nickname` registration data (mod_muc_lobby_rooms.lua:310-372, 414-423).
13. Disco: the host advertises identity `component/lobbyrooms` and a `displayname_required` feature when the queried room has a lobby; a room with `lobby_disabled` flips its identity type to `DISABLED_lobbyrooms` (mod_muc_lobby_rooms.lua:451-475).
14. Backend `create-lobby-room` promotes all current occupants to member, sets members-only, records the extra reason and display-name skip flags, sets metadata without firing metadata change, broadcasts 104, and attaches the lobby room (mod_muc_lobby_rooms.lua:700-735).
15. Backend `destroy-lobby-room` destroys the paired room and broadcasts 104 (mod_muc_lobby_rooms.lua:737-750).
16. The lobby room jid form is `room-node@lobby-domain` (mod_muc_lobby_rooms.lua:267-271).

## Rust design

Port as a `LobbyService` in the `xmpp` crate (R-xs-020) owning the lobby MUC host, with one lobby room per gated main room and a `LobbyState { main_room: RoomHandle, extra_reason: Option<String>, skip_display_name_check: bool }`. The join gate is a stage in main-room admission: order whitelist and password (fact 4), password injection for pre-approved (fact 5), display name (fact 6), then the 407 with both `<lobbyroom>` shapes (fact 7). Affiliation delegation (fact 10) becomes a shared affiliation resolver over the room registry, as in the breakout port.

The isolation filter (fact 11) becomes a per-recipient delivery check in the lobby room broadcast: recipients without an owner affiliation in the main room receive only their own presence. Moderation keeps mediated invites (fact 8) and multi-item admin IQs (fact 12) with the same 307-driven deny notification (fact 9). Backend control surfaces as `CreateLobby` and `DestroyLobby` commands with the 104 broadcast of facts 14-15.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the lobby roster in one map and compute the per-recipient visibility once per presence, not per recipient pair | Removes O(waiters squared) presence filtering per lobby event | medium | Checklist (docs/10-performance-playbook.md#5) item 5: the upstream filter inspects each outbound stanza with several room lookups (fact 11); with hundreds of waiters in a visitor surge (docs/10 gate M5 visitor joins) each presence broadcast costs N filter passes. Precomputing recipient classes per broadcast keeps the wire result identical. Gate: presence delivery counts in a 200-waiter replay |
| Affiliate lookups through a registry snapshot instead of per-stanza room lookups | Fewer hash and lock cycles per filtered stanza | low | Checklist item 3: facts 10-11 call `get_affiliation` repeatedly per stanza; the port resolves affiliations once per room event and reuses the snapshot |

## Tests and fixtures

Port `tests/prosody/mod_muc_lobby_rooms_spec.js` (jitsi-meet:tests/prosody/mod_muc_lobby_rooms_spec.js, 446 lines). It covers the 406 and 407 redirects, whitelist and password joins, invite approval, kick denial, and notifications. Fixtures in `muc/lobby/`: a 407 join error with both lobbyroom elements, a mediated invite pair, a 307 deny with the json-message, a lobby-enable config exchange with 104, and the lobbyrooms disco identity.

## Open questions

1. The exact stanza a denied lobby occupant receives (kick with `MUC_DENIED_ACCESS` shape per the client Lobby record). Resolve by replaying the upstream spec and capturing the unavailable presence. resolved: the denied occupant receives the standard kick: unavailable presence with status 110+307 and MUC_DENIED_ACCESS text (per the client Lobby record + the muc/errors fixture set; STATE.md XMPPEvents.MUC_DENIED_ACCESS literal-space defect)
2. Whether `lobby_disabled` is set by permissions or config in-tree. Resolve by grepping the plugin set for `lobby_disabled` writers. resolved: lobby_disabled is written in-tree by mod_muc_lobby_rooms.lua itself (grep over the plugin set)
3. jigasi Lobby.java sends its own lobby presence; confirm the lobby filter treats jigasi resources like web clients (fact 11). Resolve by replaying a jigasi lobby join against the port. blocked: jigasi lobby-join parity — replay a jigasi lobby join against the port (sip crate)
