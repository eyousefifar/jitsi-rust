---
id: jitsi-meet:resources/prosody-plugins/mod_muc_wait_for_host.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_wait_for_host.lua
lang: lua
loc: 117
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.wait-for-host
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-011, R-xs-020]
touchpoints: ["MUC affiliation owner", "create-persistent-lobby-room global event", "destroy-lobby-room lobby event", "room_has_host / room_host_arrived events"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_wait_for_host_spec.js"]
fixtures_needed: ["muc/wait-for-host/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_persistent_lobby.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

Holds unauthenticated guests in a persistent lobby until an authenticated host joins the room. A host is a session with a JWT `auth_token`, or a PLAIN-authenticated user whose JID domain equals `muc_mapper_domain_base`. Prosody admins such as jicofo bypass the gate and do not count as hosts (jitsi-meet:resources/prosody-plugins/mod_muc_wait_for_host.lua:1-13).

## In the system

The module loads on the main MUC component and depends on `mod_persistent_lobby` on the main VirtualHost (13). The pre-join gate creates lobbies through the global `create-persistent-lobby-room` event and destroys them through the lobby component's `destroy-lobby-room` event; `mod_persistent_lobby.lua` answers the first and `mod_muc_lobby_rooms.lua` owns the lobby mechanics behind both. `lobby_host` resolves by scanning the `lobby.<base>` component at load (35, 113-117). Without `muc_mapper_domain_base` the module disables itself (24-28).

## Behavior notes

1. With auto-owners enabled (default), `muc-occupant-joined` at priority 2 promotes a JWT-authenticated session, or a session whose occupant bare JID host equals the base domain, to `owner` affiliation. Moderated rooms are excluded; `wait_for_host_disable_auto_owners` disables the whole hook (jitsi-meet:resources/prosody-plugins/mod_muc_wait_for_host.lua:22, 38-50).
2. The pre-join hook (default priority) skips admins, health-check rooms, and rooms whose cached `room.has_host` flag is set (55-61).
3. Host detection scans current occupants: an occupant whose bare JID host is the base domain, or whose full session carries `auth_token` (the token-upgraded anonymous path), sets `room.has_host` (63-71). The flag then persists on the room object, so later joins skip the scan (8-10, 59).
4. With no host found, the module fires `room_has_host`; its own handler returns true exactly when the joining session itself carries `auth_token` or is a base-domain authenticated user (73-74, 105-111).
5. When that event answers true (first authenticated join), the module clears members-only, clears the persistent flag set by lobby creation, assigns the occupant its affiliation default role or `participant`, writes an audit log line with the creator id from `jitsi_meet_context_user`, fires `room_host_arrived`, and fires `destroy-lobby-room` on the lobby host with the rewritten room JID and reason "Host arrived." (75-92).
6. When `room_has_host` returns falsy and the room is not yet members-only, the module fires the global `create-persistent-lobby-room` with `reason = 'waiting-for-host'` and `skip_display_name_check = true` (93-101).
1. Structure (citation-gate pass, grep-verified): see `hook` (mod_muc_wait_for_host.lua:54).

## Rust design

Port as a join gate in the `xmpp` crate MUC service plus two typed events toward the lobby service (R-xs-011, R-xs-020). Types: `HostPolicy { base_domain: String, auto_owners: bool }`, room state `has_host: bool`. Host detection becomes one pass over occupants checking `home_domain == base || session.auth_token.is_some()`; cache the result in `room.has_host`. The lobby handoff becomes `LobbyRequest::Create { room, reason: WaitingForHost }` and `LobbyRequest::Destroy { room, new_jid, message }` channels consumed by the persistent-lobby and lobby-rooms ports. Keep the owner promotion rule of fact 1 as a separate `occupant-joined` stage so deployments can turn it off.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the gate runs one occupant scan per join until a host arrives, then a boolean short-circuit (fact 3). The scan is O(occupants) on an unauthenticated join only, and joins are the rare path next to messages. The cached flag is the upstream answer to repeat scans and ports directly.

## Tests and fixtures

Port `tests/prosody/mod_muc_wait_for_host_spec.js` (jitsi-meet:tests/prosody/mod_muc_wait_for_host_spec.js). Fixtures under `muc/wait-for-host/`: a guest join that creates the lobby, a token-host join that destroys it and admits the guest role assignment, a second join after `has_host` is cached, and an admin bypass.

## Open questions

1. Who else consumes `room_host_arrived` and `create-persistent-lobby-room` across deployments. Resolve by grepping external plugin repos; in-tree the consumer is the persistent-lobby record. blocked: room_host_arrived/create-persistent-lobby-room external consumers — in-tree consumer is the persistent-lobby record (corpus complete); external survey at deployment time
2. Whether the moderated-room exclusion of fact 1 also applies on visitor nodes, where `is_moderated` reads a different room namespace. Resolve when porting the visitors topology. blocked: moderated-room exclusion on visitor nodes — resolve when porting the visitors topology
