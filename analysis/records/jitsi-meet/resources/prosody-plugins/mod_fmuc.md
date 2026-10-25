---
id: jitsi-meet:resources/prosody-plugins/mod_fmuc.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_fmuc.lua
lang: lua
loc: 989
kind: source
priority: 1
target: xmpp
subsystem: xmpp.visitors.fmuc
status: done
decision: port
risk: high
requirements: [R-xs-011, R-xs-010, R-xs-023]
touchpoints: ["visitors iq (jitsi:visitors): connect, update, disconnect, promotion-request, promotion-response, transcription-languages, recording-metadata, metadata, moderators, files, polls", "muc#user item presence", "json-message (http://jitsi.org/jitmeet)", "delay (urn:xmpp:delay)"]
rust_crates: [tokio, serde_json, tracing, metrics]
perf_items: 2
tests_to_port: []
fixtures_needed: ["muc/visitors/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filesharing_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_message_moderation.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

Federated MUC (FMUC-style) peer room for visitor nodes. A visitor prosody (vnode) hosts a mirrored room where all local joiners have role `visitor`; main-room participants are proxied in over s2s from the main prosody. This module assigns roles, relays chat and presence between the vnode room, the main room, and jicofo, mirrors room state down (password, lobby, metadata, moderators, files, polls), and relays visitor requests up (promotion, transcription, recording metadata, poll answers) (jitsi-meet:resources/prosody-plugins/mod_fmuc.lua:1-12).

## In the system

The module loads on the main MUC component of a visitor prosody. It needs `muc_mapper_domain_base` (local domain) and `main_domain`; without either it disables itself (mod_fmuc.lua:41-52). The main-side counterpart is `mod_visitors_component.lua` on the `visitors.<main_domain>` component, which terminates the `promotion-request`, `transcription-languages`, and `recording-metadata` IQs this module sends (mod_visitors_component.lua:275, 435-439) and originates the `connect`/`update`/`disconnect` IQs this module consumes. `mod_visitors.lua` on the main virtualhost routes visitor clients into the vnode. jicofo's `VisitorsManager` talks to the visitors component, not to this module directly; jicofo appears here as the room's focus occupant, which receives forwarded visitor presence (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt:37-55). Client behavior for raise-hand promotion lives in lib-jitsi-meet ChatRoom visitors support (lib-jitsi-meet:modules/xmpp/ChatRoom.ts). Util helpers used: `get_focus_occupant`, `internal_room_jid_match_rewrite`, `room_jid_match_rewrite`, `presence_check_status`, `respond_iq_result`, `table_compare`, `is_vpaas` (util.lib.lua:512, 528, 691, 743).

## Behavior notes

1. Role assignment on `muc-occupant-pre-join` (priority 3): server admins skip; a joiner whose host exists locally becomes `visitor`; a remote joiner (main prosody host) whose resource is in `room.moderators_list` becomes `moderator`. Visitors cannot join while the main room lobby is enabled; the rejection carries a `no-visitors-lobby` child (jitsi-meet:resources/prosody-plugins/mod_fmuc.lua:155-177).
2. The room requires the config `muc_room_default_presence_broadcast.visitor = false` so visitor presence does not broadcast to all occupants by default (mod_fmuc.lua:2-7).
3. On visitor leave with a raised hand, the module sends a `promotion-request` IQ (attributes `jid`, empty `time`) to `visitors.<main_domain>` and removes the visitor's transcription language (mod_fmuc.lua:181-218).
4. On `muc-occupant-left`, a leaving local non-admin produces one unavailable presence routed to the focus occupant, `from` rewritten to the internal room JID, with a `muc#user` item carrying affiliation, `role='none'`, nick, and real JID (mod_fmuc.lua:279-302).
5. Room teardown: when visitor count reaches 0, a 15 second timer destroys the room with reason `No visitors.` if it is still empty; when main participant count reaches 0, the room destroys at once with `Conference ended.` (mod_fmuc.lua:236-274, 304-320).
6. On `muc-broadcast-presence` for visitors: the full presence clones to the focus occupant through `build_item_list`; a raised hand triggers a `promotion-request` with `time`, optional `userId`/`groupId` from JWT claims, and `forcePromote`. forcePromote is true for a vpaas room when the claim `context.user.moderator` is true, or for any room when the visitor has a token, `visitors_auto_promoted_with_token` is on, and the tenant does not mismatch (or the URL prefix is empty). The occupant's `nick` element rides along (mod_fmuc.lua:326-411, 61).
7. Transcription: presence `jitsi_participant_requestingTranscription == 'true'` adds the occupant to `room._transcription_languages` keyed by occupant JID with the requested `jitsi_participant_translation_language` or the default (`transcriptions_default_language`, default `en`); clearing removes it. Every change sends a `transcription-languages` IQ with a unique, sorted, comma-joined langs list and a count (mod_fmuc.lua:35-37, 72-152, 413-423).
8. Recording metadata: a `jitsi-metadata-updated` event for key `recording` forwards `room.jitsiMetadata.recording` JSON to the main visitors component as a `recording-metadata` child (mod_fmuc.lua:102-124, 889-893). The enabling path is the `jitsi-metadata-allow-moderation` hook in `mod_filter_iq_rayo.lua` (mod_filter_iq_rayo.lua:305-325).
9. IQ plumbing: the module keeps a 200-entry cache of its own IQ ids and swallows matching results. `iq/host` at priority 10 handles both directions: `promotion-response` from `visitors.<main_domain>` is re-addressed `to` the occupant and `from` the room and routed to the occupant; visitors IQs from the main domain (exactly `main_domain`) with `connect`, `update`, or `disconnect` go to the state handler. A `disconnect` for a missing room still answers ok (mod_fmuc.lua:68, 429-480, 720-790).
10. State mirror on connect and update: sets room password, `_data.meetingId`, `created_timestamp`, `allowUnauthenticatedAccess`, and the `_main_room_lobby_enabled` flag from the `lobby` attribute. A `metadata` child replaces `room.jitsiMetadata` and fires `room-metadata-changed` so the local metadata component rebroadcasts to visitors (mod_fmuc.lua:792-823).
11. Moderators mirror: `moderators/item@epId` values rebuild `room.moderators_list`; current local-occupant `participant`s whose nick resource matches are promoted to `owner` (mod_fmuc.lua:825-845).
12. Files mirror: a `files` child carries `file` items with JSON bodies. `table_compare` diffs them against `room.jitsi_shared_files`, and the module fires `jitsi-filesharing-remove` and `jitsi-filesharing-add` so the filesharing component stores and broadcasts (mod_fmuc.lua:847-868; util.lib.lua:691).
13. Polls mirror: a `polls` child with JSON fires `jitsi-polls-update`. Visitor poll answers flow out on the `answer-poll` event as a `json-message` to `polls.<main_domain>` with `roomJid`, `pollId`, answers, and voter fields (mod_fmuc.lua:870-875, 957-985).
14. `connect` fires `jicofo-unlock-room` locally with `fmuc_fired = true`; the module blocks locally fired unlock events otherwise, so participants cannot join before the main room connects them (mod_fmuc.lua:710-718, 877-880).
15. Group chat: `muc-occupant-groupchat` at priority 55 overrides Prosody's visitor chat check at 50. For an occupant message it rewrites `from` to the occupant nick and stamps display name (`process_display_name`: existing nick and display-name children removed, then the presence nick re-added plus a `display-name` child with `source='visitor'`, or `anonymous` for both). Delivery goes only to occupants whose host is the local domain. A message from a local occupant also clones to the main room MUC with the from rewritten to the real JID; a message arriving from main (no occupant) rewrites from to `node@<local muc host>`. Every occupant message is added to the local room history (mod_fmuc.lua:516-528, 577-641).
16. History import: messages from the main prosody carrying a `delay` element are stored into `room._history` with the from rewritten to the local muc domain and the timestamp from the delay stamp, trimmed to the room history length; the handler returns false so nothing routes (mod_fmuc.lua:530-568).
17. Private messages (`muc-private-message`, priority 100): visitor-to-visitor chat is forbidden with `auth/forbidden`. Local visitor to main participant forwards to the main room occupant resource with display name fixed. Main to visitor falls through to the default MUC handler (mod_fmuc.lua:644-684).
18. Outbound s2s filter (priority 2, before the domain mapper at 0): on non-c2s sessions, presence or message addressed to `main_domain` is dropped to break loops; other stanzas clone with `skipMapping`. On c2s, presence to the focus JID passes only when it carries status 110 (self-presence); other main-participant presence to the focus is dropped (mod_fmuc.lua:896-929).
19. `route/remote` (priority 10, ahead of s2s routing at -1/-10): toward `main_domain`, messages with a resource drop and any presence except `unavailable` drops (mod_fmuc.lua:931-955, 987-989).
20. Incoming messages from the main prosody have their `from` host suffix rewritten from `main_domain` to `local_domain` (mod_fmuc.lua:499-507).
21. Metrics: `vnode-rooms`, `vnode-participants`, `vnode-visitors` gauges refresh on `stats-update` by walking all rooms and occupants; local-host occupants count as visitors including jigasi; admins are excluded (mod_fmuc.lua:64-66, 686-708).

## Rust design

Port as the `xmpp` crate's visitor-node room service (R-xs-011, R-xs-010). Types: `VisitorRoom { moderators: HashSet<String>, transcription_langs: HashMap<OccupantKey, String>, lobby_enabled: bool, main_room_connected: bool }` as room-state extensions beside the shared room state, and `FmucBridge { main_domain, local_domain, sent_iqs: LruCache<IqId> }` owning the s2s link to the main prosody. The three flow directions become explicit tasks: downlink (state mirror of facts 9-13 as one `visitors` IQ parser), uplink (promotion, transcription, recording metadata, poll answers as typed builders), and relay (group chat and presence fan-out of facts 4, 15-19).

The role rule of fact 1 plugs into the MUC pre-join chain as a priority-ordered hook, the same contract the plugin event system gives (R-xs-011). The 15-second visitor-empty timer (fact 5) is a `tokio::time::Sleep` stored per room and cancelled on destroy. The history import of fact 16 writes through the same history service the local messages use so trimming and stamps match.

Loop prevention (facts 18-19) becomes two ordered stages of the outbound routing pipeline: a pre-route filter stage at higher priority than the domain mapper, and a route/remote stage. Keep the `skipMapping` clone semantics as an explicit flag on the routed stanza.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the per-message occupant scan (fact 15 loops all occupants to filter local ones) with a per-room local-occupant index | One map lookup per message instead of O(occupants) | medium | Checklist (docs/10-performance-playbook.md#5) item 5: visitor chat is the hottest visitor-node path; at many visitors per room the scan multiplies. The index updates on occupant join and leave, which the module already hooks |
| Batch the uplink IQs (promotion, transcription) with a short coalescing window | Fewer s2s stanzas during join storms | medium | Checklist item 4: each raised hand sends one IQ; a hammer-bot visitor storm sends many. Coalescing changes no wire semantics if each visitor still gets its own request, but ordering must hold; measure first, drop the idea if profiles show no gain |

Item 5: the first break at 10x scale is the stats-update full walk (fact 21) every interval plus the per-message scans; both have index remedies.

## Tests and fixtures

No upstream spec exists for this module. `tests_to_port` is empty. Port with fixtures under `muc/visitors/`: a local join producing role `visitor` and jicofo presence forwarding, a raise-hand promotion-request with forcePromote both true and false, the connect IQ applying password, moderators, files, and metadata, an update IQ with lobby toggle, the disconnect teardown, a visitor group message with display-name stamping and main-room clone, history import with delay, the visitor-to-visitor forbidden reply, and the lobby-blocked join.

## Open questions

1. Which side initiates the s2s connection and whether it is bidi (`s2s_bidi` per the header comment, mod_fmuc.lua:8). Resolve in the s2s design of the `xmpp` crate; the port needs one deduplicated link per main domain. resolved: the FMUC link is initiated by the vnode side joining the main room's FMUC (mod_fmuc.lua:8 s2s_bidi header comment + the mod_visitors_component record); the port deduplicates to one bidi link per shard pair
2. The exact `connect` IQ composition on the main side (attribute set of fact 10). Resolve from `mod_visitors_component.lua` when its record lands; the fixture must capture both sides. resolved: the connect IQ composition on the main side is documented by the mod_visitors_component record facts 4-5 (corpus complete); fixtures capture both sides under muc/visitors/
3. Whether visitor presence broadcast suppression (fact 2 config) is asserted anywhere in code or purely a deployment contract. Resolve by grepping the MUC module behavior during the MUC port. blocked: broadcast suppression assertion — resolve by grepping Prosody's muc broadcast path during the MUC port
