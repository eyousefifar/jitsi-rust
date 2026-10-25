---
id: jitsi-meet:resources/prosody-plugins/mod_visitors.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_visitors.lua
lang: lua
loc: 608
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: high
requirements: [R-xs-008, R-xs-010, R-xs-011]
touchpoints: ["visitors@jitsi:visitors", "connect@jitsi:visitors", "update@jitsi:visitors", "disconnect@jitsi:visitors", "MUC presence (http://jabber.org/protocol/muc#user)", "s2s federation"]
rust_crates: [tokio, serde_json, quick-xml]
perf_items: 2
tests_to_port: []
fixtures_needed: ["visitors/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_messages.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/RoomMetadata.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_filter_access.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

The main-server half of visitor mode. Loaded on the main VirtualHost, it mirrors the main room onto visitor nodes (vnodes): it sends `visitors` IQs (`connect`/`update`/`disconnect`) to each vnode's conference service, replays MUC history and every occupant presence/message change to connected vnodes over s2s, and routes visitor messages back into the main room (jitsi-meet:resources/prosody-plugins/mod_visitors.lua:1-10).

## In the system

`mod_visitors_component.lua` fires `jitsi-connect-vnode`/`jitsi-disconnect-vnode` when jicofo decides the vnode set; this module answers both events (mod_visitors_component.lua:197-223; mod_visitors.lua:223, 256). The vnode side is a second Prosody with `conference.visitorsN.domain` per the header (mod_visitors.lua:2-8); messages from vnodes pass the `jitsi-visitor-groupchat-pre-route` filter answered by `mod_filter_messages` and `mod_muc_meeting_id` (mod_visitors.lua:431; mod_filter_messages.lua:141, 143; mod_muc_meeting_id.lua:339). Message moderation broadcasts arrive via the `jitsi-message-moderated` event fired by `mod_muc_message_moderation` (mod_muc_message_moderation.lua:276; mod_visitors.lua:400-414).

## Behavior notes

1. Requires `main_muc`; advertises disco identity `component/visitors` so jicofo can discover the component address (mod_visitors.lua:31-38; discovery in the VisitorsManager record fact 1).
2. Per-room state `visitors_nodes[room_jid].nodes[conference_service]` counts mirrored main participants; a vnode with count 0 is still connected until a disconnect event (mod_visitors.lua:42-51, 260-277).
3. `send_visitors_iq` builds an IQ `set` to `<prefix>.<vnode>.meet.jitsi` with the `visitors` element naming `room@<that service>` and a typed child (`connect`/`update`/`disconnect`) carrying the room password, lobby flag, meetingId, createdTimestamp, and allowUnauthenticatedAccess (mod_visitors.lua:60-77).
4. The `update` child adds a `moderators` list (occupant epIds with role moderator, admins excluded), shared files, and existing polls as JSON; the room's `jitsiMetadata` is appended as a `metadata` child on both connect and update (mod_visitors.lua:79-136).
5. `connect_vnode` sends an initial `update`, replays MUC history with rewritten virtual froms, then forwards every non-admin occupant's presence to the vnode (rewritten to/from, plus MUC `<x>` and the room password when set), and only then sends `connect` (mod_visitors.lua:160-222).
6. Its own IQ results and errors are consumed through `sent_iq_cache` in an `iq/host` handler (mod_visitors.lua:40, 226-239).
7. Unavailable presences from vnodes with status 110 (self) decrement the node count; cleanup happens only on a jicofo disconnect (mod_visitors.lua:260-277).
8. Occupant presence changes, leaves, and joins are cloned to every connected vnode with rewritten to/from; a join by a moderator first triggers a fresh `update` IQ so the vnode learns the new moderator list (mod_visitors.lua:288-376).
9. Groupchat from main participants is cloned to each vnode; the same hook name, registered a second time at priority 55, accepts messages from known vnodes (no local occupant), applies the `jitsi-visitor-groupchat-pre-route` filter, routes them to every local occupant, adds them to MUC history, and re-forwards to the other vnodes (mod_visitors.lua:378-396, 416-456).
10. Message moderation broadcasts (room-sent, not occupant-sent) are forwarded to vnodes via the `jitsi-message-moderated` event (mod_visitors.lua:397-414).
11. Private chat messages from known vnodes are routed to the target occupant with an XEP-0033 `addresses/ofrom` element preserving the visitor's original JID for replies, and from rewritten to the room node (mod_visitors.lua:458-528).
12. Room password changes (config submit with status 104), owner grants by non-admins, poll creation and answers, metadata changes, and lobby enable/disable all trigger fresh `update` IQs to every connected vnode (mod_visitors.lua:533-608).
13. On main-room destroy the module sends `disconnect` to every vnode and clears the room state (mod_visitors.lua:338-351).
14. Identity filtering: with `hideDisplayNameForGuests` set on the room, presence clones are stripped of nick/email/stats-id via `util.filter_identity_from_presence` before they reach vnodes (mod_visitors.lua:146-157; util.lib.lua:778-799).

## Rust design

Port as the visitor-mirroring service of the `xmpp` crate (R-xs-008). Types: `VisitorMirror { mirrors: RoomMap<HashMap<VNodeService, MirrorState>> }` with `MirrorState { main_participants: usize }`. The IQ builder of facts 3-4 is a serializer over the typed `visitors` model (same `crates/protocol` types as the visitors-component record). Presence/message mirroring becomes a MUC event subscriber that fans out cloned stanzas; the port keeps upstream's cheap `st.clone` per vnode (no diffing) unless profiling says otherwise. The s2s boundary is explicit: stanza from-host must be a connected vnode for inbound routes (facts 9, 11), which upstream checks through the `visitors_nodes` map itself. History replay (fact 5) reuses the MUC history store behind the same `muc-get-history` iterator contract.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Batch per-vnode stanza fan-out into one s2s write per flush | One TCP write per vnode per event burst instead of one per stanza | medium | Checklist item 4 (docs/10-performance-playbook.md#5): every occupant presence/message change is cloned per connected vnode (facts 8-9); a 10-way vnode room in a busy meeting multiplies stanza sends 10x. Batch at the s2s connection layer; wire bytes unchanged |
| Skip the full `update` IQ on moderator joins by diffing the moderator list | Smaller IQ payloads on large rooms | low | Checklist item 1: fact 8 rebuilds moderators, files, polls, and metadata on every moderator join; a diff-based update sends only the delta. Must keep the full-update path for connect (fact 5) |

## Tests and fixtures

No upstream test spec exists (`unverified`; none under jitsi-meet/tests/prosody), so `tests_to_port` is empty. The contract spans the visitors-component record (control plane) and the client records. Fixtures under `visitors/`: a connect sequence (update, history replay messages, occupant presence, connect IQ), a main-participant message mirrored to two vnodes, an inbound vnode message routed locally with history add, and a disconnect sequence (facts 5, 9, 13). — blocker: needs the referenced upstream source (not under reference/)

## Open questions

1. The vnode-side Prosody configuration (what `conference.<vnode>.meet.jitsi` runs) lives in docker-jitsi-meet's visitors.cfg.lua, not in this repo. Resolve when docker-jitsi-meet enters scope (worklist id `docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua`). blocked: vnode-side config (visitors.cfg.lua) — docker-jitsi-meet is IN the corpus now (analysis/records/docker-jitsi-meet/prosody/rootfs/defaults/conf.d/visitors.cfg.md): resolve there (corpus complete)
2. Whether the MUC history replay honors per-room history limits and how `muc-add-history` tags `visitor = true` downstream (fact 9 passes it in the event). Resolve by reading Prosody core's history handler during the MUC port. Unverified. blocked: history replay limits + muc-add-history visitor tag — cite Prosody core history handling at the MUC port
