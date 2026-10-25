---
id: jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_visitors_component.lua
lang: lua
loc: 788
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: high
requirements: [R-xs-007, R-xs-008, R-xs-011]
touchpoints: ["visitors@jitsi:visitors", "connect-vnode@jitsi:visitors", "disconnect-vnode@jitsi:visitors", "promotion-response@jitsi:visitors", "jitsiMetadata.visitors", "json-message (http://jitsi.org/jitmeet)"]
rust_crates: [tokio, serde_json, quick-xml, reqwest, jsonwebtoken]
perf_items: 1
tests_to_port: []
fixtures_needed: ["visitors/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/VisitorsIq.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.emuc.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

The visitors component: the Prosody-side authority of the visitors (large-meeting split) feature. It receives vnode connect/disconnect decisions from jicofo, promotion requests from visitor nodes over s2s, relays approval to moderators as json-messages, gates visitor joins on the main MUC, aggregates per-vnode transcription data into room metadata, and calls the external visitors queue service on go-live (jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua:1-60).

## In the system

jicofo's `VisitorsManager` discovers this component by disco type `visitors` and sends `visitors` IQs with connect/disconnect-vnode children (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt:41-67; element model in the VisitorsIq record). The client-side counterpart is `strophe.emuc.ts`, which consumes the promotion-response IQ and its `focusjid` attribute (lib-jitsi-meet:modules/xmpp/strophe.emuc.ts:253-283; see that record's fact 6). `mod_visitors.lua` answers the `jitsi-connect-vnode`/`jitsi-disconnect-vnode` events this module fires on the main vhost context (mod_visitors_component.lua:197-223; mod_visitors.lua:223, 256). The visitors record flagged this file's `focusjid` write at mod_visitors_component.lua:140-141 — the attribute the wire model lacks (VisitorsIq.md fact 7). ASAP tokens for the queue-service call come from `token/util.lib.lua` (:495).

## Behavior notes

1. Options: `visitors_ignore_list` (domains exempt from visitor checks), `auto_allow_visitor_promotion`, `always_visitors_enabled` (default true), `visitors_queue_service`; `muc_domain_base` is mandatory (mod_visitors_component.lua:35-51).
2. The `iq/host` hook (priority 10) is the single entry: it consumes results for its own sent IQs, ignores non-set/get, requires a `visitors` child, and rejects `set` stanzas that did not arrive over `s2sin` (mod_visitors_component.lua:255-284, 510).
3. The room is resolved through the multidomain rewrite; a missing room logs and returns true (component answers anyway) (mod_visitors_component.lua:286-293, 400).
4. `connect-vnode`/`disconnect-vnode` children are honored only from admins (jicofo); they fire `jitsi-connect-vnode`/`jitsi-disconnect-vnode` and maintain `visitors_promotion_map`, `visitors_promotion_requests`, and a per-room 16-entry `_connected_vnodes` cache; disconnecting the last vnode clears the room state (mod_visitors_component.lua:197-223, 322-333).
5. Promotion requests arrive as `promotion-request` from a connected vnode (anything else is logged as forged). With auto-allow (option or `metadata.visitors.autoPromote`) and a raise-hand time, the component immediately replies with a `visitors` IQ `set` carrying `room`, the `focusjid` attribute (the focus occupant's bare JID), and a `promotion-response` child with a fresh UUID username and `allow='true'` (mod_visitors_component.lua:90-147; focusjid write at :140-141).
6. Force-promote (`forcePromote` attribute) is honored for vpaas rooms, rooms without moderator data, `allModerators` rooms, or when the requesting user/group id is in `room._data.moderators` (mod_visitors_component.lua:99-114).
7. Without auto-allow, the request becomes a json-message `{type:'visitors', room, action:'promotion-request', nick, from, on}` sent to every non-admin moderator occupant; the message is stored per room so moderators who join later (or are granted owner) receive the backlog (mod_visitors_component.lua:149-191, 607-645).
8. `transcription-languages` children update per-vnode language sets and counts; the aggregates land in `jitsiMetadata.visitors.transcribingLanguages/Count` and fire `room-metadata-changed` so the metadata component broadcasts them (mod_visitors_component.lua:228-251, 336-367).
9. `recording-metadata` children (JSON) from a connected vnode are applied to `jitsiMetadata.recording`, again firing `room-metadata-changed` (mod_visitors_component.lua:373-394).
10. Every processed IQ gets a result via `respond_iq_result` (mod_visitors_component.lua:400-401).
11. Moderator approval arrives on `jitsi-endpoint-message-received` with `action='promotion-response'` (single `id` or `ids` list) or `action='demote-request'`; only moderators may send it. Approval replies to the vnode with the same `visitors`+`focusjid`+`promotion-response` IQ shape as fact 5 (mod_visitors_component.lua:404-443, 647-699).
12. The main-MUC `muc-occupant-pre-join` hook (priority 7, after muc_meeting_id) auto-allows: live+auto-allow rooms, ignore-listed domains, users in `room._data.moderators`/`participants`. Approved visitors get the room password injected into their join `<x>` so the password challenge passes, and land in `metadata.visitors.promoted`; unapproved visitors are denied with `cancel/not-allowed` plus a `promotion-not-allowed` child (mod_visitors_component.lua:516-599).
13. vpaas special case: a token with `context.user.role == 'visitor'` cannot join the main room before visitors go live (`no-main-participants` child); non-jaas rooms with a participants list deny joiners not on it unless members-only (lobby passes them through) (mod_visitors_component.lua:575-599).
14. A global `pre-jitsi-authentication` handler returns `session.customusername` for previously promoted users, so they can reconnect with their requested JID; `mod_auth_token` consumes that value in username resolution (mod_visitors_component.lua:755-769; mod_auth_token record fact 4).
15. On go-live (room created, metadata key `visitors`, metadata changed, or first occupant when `visitors_queue_service` is set) the component POSTs `{conference}` to `<queue_service>/golive` with an ASAP bearer token, once per room (mod_visitors_component.lua:447-508, 701-736).
16. `always_visitors_enabled` appends a `muc#roominfo_visitorsEnabled` boolean field to the MUC disco#info result and config form (mod_visitors_component.lua:738-752).
17. Breakout escape hatch: a participant leaving a breakout with status `switch_room` is pre-approved in the main room's promotion map (mod_visitors_component.lua:773-788).
18. The known-bug line `not affiliation == 'owner'` at :632 parses as `(not affiliation) == 'owner'`, so the owner check is dead and the hook resends the backlog on every affiliation change with an actor. Preserve-or-fix is a port decision, not an accident (mod_visitors_component.lua:627-645).

## Rust design

Port as an `xmpp` crate component service (R-xs-007, R-xs-008). Types: `VisitorsComponent { promotion_map: RoomMap<HashMap<Username, PromotionRoute>>, promotion_requests: RoomMap<HashMap<FromJid, StoredRequest>>, vnodes: RoomMap<ConnectedVnodes> }`. The promotion IQ builder serializes `visitors` with `room`, `focusjid`, `promotion-response` exactly as fact 5 — this is the wire shape the VisitorsIq record's fact 8 requires (typed `focusjid` + promotion-response in `crates/protocol`). s2s trust: the `origin.type == s2sin` and connected-vnode checks of facts 2 and 5 become an enum on the IQ source; unknown sources are rejected before any room lookup. Moderator notifications reuse the json-message publisher; the pre-join gate slots into the MUC join pipeline next to the token gate (facts 12-13) with the same child-element error replies. Fix the fact-18 comparison bug in the port (affiliation == owner), noting the behavior change.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Room-keyed sharded maps instead of two process-wide Lua tables | Removes the single global lock on promotion state | low | Checklist item 3 (docs/10-performance-playbook.md#5): promotion requests and pre-join checks both touch `visitors_promotion_map`; under a mass visitor redirect (docs/10 gate M5 join storm) every join probes it. Shard by room JID hash |

## Tests and fixtures

No upstream test spec exists for this component (`unverified`; none under jitsi-meet/tests/prosody), so `tests_to_port` is empty. Contract sources: the VisitorsIq and VisitorsManager records (focus side), the strophe.emuc record (client side), and the `mod_visitors.lua` record (vnode side). Fixtures under `visitors/`: a jicofo connect-vnode IQ set and result; a promotion-request from a vnode and the auto-allow promotion-response IQ with `focusjid` (facts 4-5); a moderator approval json-message and its vnode reply; a denied pre-join with the `promotion-not-allowed` child (fact 12). — blocker: needs the referenced upstream source (not under reference/)

## Open questions

1. The `VisitorsManager` record's open item: which component-sent IQs the focus still needs to route upstream (its receive path is a stub). The promotion-response IQ goes to the vnode's jicofo, not the main focus; resolve by tracing the vnode-side jicofo (visitors jicofo instance) when the focus port reaches visitor mode. resolved: the routing answer: the promotion-response IQ goes to the vnode's jicofo (the client follows the focusjid redirect), while generic component-sent IQs needing focus routing are enumerated in the VisitorsManager record resolution (corpus cross-linked)
2. Whether `promotion-response` `allow` should be the string "true" only or also boolean-ish "false" (fact 11 passes `approved and 'true' or 'false'`). Resolve by parsing `strophe.emuc.ts:269-282` during the client-conformance fixtures. resolved: the client parses String(getAttribute(response,'allow')).toLowerCase() === 'true' (strophe.emuc.ts:269-282) — anything non-'true' is rejection; upstream emits 'true'/'false' strings, parity keeps that
