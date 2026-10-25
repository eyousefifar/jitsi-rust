---
id: jitsi-meet:resources/prosody-plugins/mod_polls_component.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_polls_component.lua
lang: lua
loc: 560
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.polls
status: done
decision: port
risk: medium
requirements: [R-xs-007, R-xs-010, R-xs-023]
touchpoints: ["json-message (http://jitsi.org/jitmeet) polls payloads", "disco#info identity type=polls", "jitsiMetadata.permissions.pollCreationRestricted", "poll-created / answer-poll events", "jitsi-polls-update event"]
rust_crates: [tokio, serde_json, quick-xml, tracing]
perf_items: 1
tests_to_port: ["tests/prosody/mod_polls_component_spec.js"]
fixtures_needed: ["muc/polls/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/Polls.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_measure_message_count.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

Server state and fanout for the polls feature. It stores every poll and its voters per room, broadcasts poll events as `json-message` payloads, replays the full poll state to joining occupants, and relays visitor-node poll updates back into the visitor topology (jitsi-meet:resources/prosody-plugins/mod_polls_component.lua:1-3, 114-117).

## In the system

The module installs its room hooks on both the conference and the breakout MUC components, and advertises the disco identity type `polls` on the main VirtualHost (553-560). The client discovers the component through that identity into `pollsComponentAddress` (lib-jitsi-meet:modules/xmpp/xmpp.ts:733-735) and sends `new-poll` and `answer-poll` `json-message` stanzas to it (lib-jitsi-meet:modules/xmpp/Polls.ts:52-79). `mod_visitors.lua:562-596` consumes the `poll-created` and `answer-poll` events to request updates from visitor nodes, whose results come back as `jitsi-polls-update`. The `pollCreationRestricted` check reads `room.jitsiMetadata`, which `mod_room_metadata_component` maintains.

## Behavior notes

1. The `message/host` handler processes only non-groupchat messages without a body carrying a `json-message` child (namespace `http://jitsi.org/jitmeet` or none) (jitsi-meet:resources/prosody-plugins/mod_polls_component.lua:118-130).
2. Room resolution differs by session type. From `s2sin` (a visitor prosody) the stanza must carry a `roomJid` attribute on the json-message child, rewritten through `room_jid_match_rewrite`. From a local client the main room comes from the session's `jitsi_web_query_room` and `jitsi_web_query_prefix`, then the occupant resolves by real JID, with a breakout room fallback (132-157). An unresolvable occupant or room drops the message (153-161).
3. Payload guard: a json-message of 1024 characters or more is discarded, as is any JSON decode failure (21-22, 164-174). Non-poll commands pass through untouched (176-178).
4. `validate_polls` requires `type == 'polls'`, a string `pollId`, command `new-poll` or `answer-poll`, and a non-empty `answers` array; `new-poll` answers carry string `name` fields plus a string `question`, `answer-poll` answers are booleans (37-74).
5. Voter identity comes from the occupant nick resourcepart and the XEP-0172 `nick` presence child. For `s2sin` messages the module trusts the payload's `senderId` and `senderName` (76-92, 194-197).
6. `new-poll` on a visitor node is rejected with `cancel/not-allowed` (199-204). The room accepts at most 128 polls (`POLLS_LIMIT`); a duplicate `pollId` is rejected with `not-allowed` (208-217).
7. When room metadata sets `permissions.pollCreationRestricted`, the sender needs the `create-polls` feature in `jitsi_meet_context_features`, or the module replies `cancel/not-allowed` (219-224).
8. A stored poll keeps `{pollId, senderId, senderName, question, answers[{name}]}` in `room.polls.by_id` and `room.polls.order`. The broadcast reuses the sender payload with `answers` replaced by the sanitized name-only list, `senderId` set, and `type` set to `polls`; `poll-created` fires with compact `{key, name}` answers (226-269).
9. `answer-poll` on an unknown pollId is ignored silently (270-275). A vote identical to the voter's previous vote set is dropped (279-303). Otherwise the module removes all of the voter's prior votes across answers, records the new true answers with `{id, name}`, broadcasts the payload with `senderId` and `senderName` added, and fires `answer-poll` with per-answer `{key, value, name}` (305-363).
10. Broadcasts route one pre-encoded stanza to every occupant; on a visitor prosody only occupants with role `visitor` receive them (105-112).
11. Room state initializes on `muc-room-created`, skipping health-check rooms (434-444).
12. On `muc-occupant-joined` the joiner receives one `old-polls` message with the full ordered poll array, including voters (446-474).
13. `jitsi-polls-update` on a visitor node adopts the whole poll list when the room has no polls and one occupant (jicofo only) (478-489). Otherwise it finds a poll absent by id and broadcasts it as `new-poll`; if none is new, `find_updated_poll` diffs voter sets to reconstruct one sender's answers, rewrites local history, and broadcasts a reconstructed `answer-poll` carrying the internal `roomJid` (491-549).

## Rust design

Port as an `xmpp` crate component service (R-xs-007, R-xs-023). Types: `Poll { poll_id: String, sender_id: String, sender_name: Option<String>, question: String, answers: Vec<PollAnswer> }`, `PollAnswer { name: String, voters: Vec<Voter> }`, and room state `PollState { by_id: HashMap<String, usize>, order: Vec<Poll>, }` with the count derived from `order.len()` (fact 11's triple collapses). Wire payloads are `serde_json` values with the exact field sets of facts 8, 9, and 12; the sanitized-broadcast step of fact 8 becomes an explicit `sanitize` function so sender fields never leak.

The permission gate of fact 7 reads the room metadata port's `permissions` struct and the session's feature set. The visitor path of fact 13 becomes a `PollsSync` message from the visitors service carrying the full poll list; keep the initial-state shortcut and the voter-diff reconstruction exactly, since visitor nodes depend on them. The two events become typed channel messages consumed by the visitors port (mod_visitors.lua:562-596).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Store voter membership per answer as a HashSet keyed by occupant id, with the Vec kept only for replay order | O(1) duplicate-vote detection; removes the O(answers x voters) scans of facts 9 and 13 per vote | low; identical wire output | Checklist (docs/10-performance-playbook.md#5) item 5: at 100+ participants every vote re-scans every voter list, and visitor nodes repeat the scan in `find_updated_poll`. Votes on a large poll are the hottest poll path |

## Tests and fixtures

Port `tests/prosody/mod_polls_component_spec.js` (jitsi-meet:tests/prosody/mod_polls_component_spec.js); the spec notes rooms need a focus join first to satisfy the meeting-id lock (line 96). Fixtures under `muc/polls/`: a new-poll broadcast with sanitized answers, the `old-polls` join replay, a vote broadcast, an identical-vote drop, the 128-poll cap rejection, a restricted-creation rejection, and a visitor `jitsi-polls-update` reconstruction.

## Open questions

1. The exact `is_feature_allowed` semantics for moderator bypass (util.lib.lua:295). Resolve from that function when the permission port lands. resolved: is_feature_allowed = features[ft]=='true' or features[ft]==true, else is_moderator (util.lib.lua:295-300, clone verified)
2. Whether the visitor `find_updated_poll` diff of fact 13 can misattribute when two voters change in one update batch. Upstream picks the last sender found. Resolve with a multi-voter fixture. blocked: multi-voter find_updated_poll misattribution — needs a two-voter fixture (upstream picks the last sender)
