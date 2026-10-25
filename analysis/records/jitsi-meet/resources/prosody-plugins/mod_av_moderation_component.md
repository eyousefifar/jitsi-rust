---
id: jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_av_moderation_component.lua
lang: lua
loc: 437
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.av-moderation
status: done
decision: port
risk: medium
requirements: [R-xs-022, R-xs-007]
touchpoints: ["av_moderation message element", "json-message (http://jitsi.org/jitmeet)", "disco#info identity type=av_moderation", "jitsiMetadata startMuted"]
rust_crates: [tokio, serde_json, quick-xml, tracing]
perf_items: 0
tests_to_port: []
fixtures_needed: ["muc/av-moderation/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/AVModeration.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_allowners.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_features_identity.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Server component for AV moderation. It accepts moderator commands as plain messages, keeps one enable flag and one whitelist per media type on the room, broadcasts state as `json-message` payloads, and writes the `startMuted` room metadata that jicofo enforces for late joiners (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:1-437).

## In the system

The component binds with option `muc_component` (the conference MUC host) and `muc_mapper_domain_base` (mod_av_moderation_component.lua:14-24). The client half is `lib-jitsi-meet:modules/xmpp/AVModeration.ts`, which sends the commands and diffs the whitelist updates (see that record). It discovers the component by the disco identity type `av_moderation` registered here through `jitsi-add-identity` (mod_av_moderation_component.lua:433-437; client side lib-jitsi-meet:modules/xmpp/xmpp.ts:642-644). The `jitsiMetadata.startMuted` write reaches clients through `mod_room_metadata_component` and drives jicofo's start-muted invite extension (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:378-381).

## Behavior notes

1. Commands arrive as `<message><av_moderation/></message>` with either `enable='true'|'false'`, `jidToWhitelist`, or `jidToBlacklist`, always with `mediaType` limited to `audio`, `video`, `desktop`; a missing or wrong media type drops the command (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:224-233).
2. The sender must be an occupant of the room named by the session's `jitsi_web_query_room` and hold role `moderator`; otherwise the message is dropped (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:213-222). Failures return false from the `message/host` hook; the bounce condition is Prosody's default (unverified).
3. Enable seeds the whitelist with every current moderator except the focus, sets `jitsiMetadata.startMuted[mediaType] = true` while saving the old value in a restore map, and records the actor (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:156-184).
4. Enable is rejected as a no-op when the media type is already moderated; disable is a no-op when it is not (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:239-249). This answers an open question in the AVModeration.ts record: the server is idempotent by rejection.
5. Disable removes the media type from moderation, restores the saved `startMuted` value, and clears the whole state when no media type remains (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:245-268).
6. `notify_occupants_enable` broadcasts `json-message` JSON `{type: 'av_moderation', enabled, room, actor, mediaType}` to all occupants, or one occupant (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:54-75).
7. `notify_whitelist_change` sends two payload shapes: moderators and admins get the full `whitelists` map plus `removed` flag and `mediaType`; the affected participant gets `approved: true` or `removed: true` with no whitelist (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:83-132). Empty whitelist arrays are sanitized away because cjson encodes them as `{}` (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:94-99).
8. Whitelist entries are rewritten occupant nick JIDs, not bare jids; `jidToWhitelist` is matched through `room_jid_match_rewrite` for multidomain forms (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:166, 284, 310; util.lib.lua:71, 94).
9. `jidToWhitelist` when moderation is off sends only `notify_jid_approved` to the target: a moderator asking one participant to unmute without enabling moderation (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:301-305, 139-154). This answers the other AVModeration.ts open question: yes, per-jid approves exist without a whitelist.
10. On occupant join (hook priority -2, after allowners) the component informs the joiner of enabled media types, auto-whitelists and informs new moderators, and skips health-check rooms and server admins (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:336-391).
11. Room preset `av_can_unmute == false` auto-enables moderation for all three media types when the first moderator joins (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:345-363).
12. On `muc-set-affiliation` to `owner` the new owner is pushed onto every enabled whitelist and moderators are notified (jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua:394-422).

## Rust design

Port as an `xmpp` crate component service (R-xs-007, R-xs-022). Types: `AvModerationState { moderated: [bool; 3], whitelists: [Vec<String>; 3], actors: [Option<String>; 3], start_muted_restore: [Option<bool>; 3] }` stored per room, indexed by a `MediaType` enum with exactly `Audio`, `Video`, `Desktop`.

Message handling: a router entry for the component host validates moderator role and media type (facts 1-2), then applies the command. Notifications build `serde_json` values with the exact field set of facts 6-7 and route through the metadata service for the `startMuted` write of fact 3. Keep the empty-array sanitization of fact 7 as an explicit serializer step so clients always see an object, never an array, for `whitelists`.

The whitelist is a `Vec` that can contain duplicates from push paths (facts 10, 12 push without a dedup check except in fact 10's moderator path); port it as an ordered set to preserve the dedup intent while keeping JSON shape stable. `unverified` whether upstream ever serves duplicates to clients; conformance fixtures must capture a real broadcast.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the component runs per moderator action and per join, not per packet or per stanza burst. The heaviest op is the whitelist broadcast on join, one JSON encode per moderator per join; at 100+ participants the docs/10 gate M5 join storm multiplies this, but each encode is small. The upstream linear `get_index_in_table` scan (mod_av_moderation_component.lua:31-37) stays proportional to whitelist length, which moderation practice keeps tiny.

## Tests and fixtures

No upstream test spec exists for this component (`unverified`; none found under jitsi-meet/tests/prosody), so `tests_to_port` is empty. Decision: port with the client record `lib-jitsi-meet:modules/xmpp/AVModeration.ts` as the behavior contract and conformance fixtures as the gate. Fixtures under `muc/av-moderation/`: an enable command and the enable broadcast, a whitelist add with both payload shapes of fact 7, a remove, a disable with restored `startMuted`, a join-during-moderation exchange, and the disco#info identity.

## Open questions

1. What error stanza a dropped command produces (fact 2 returns false; Prosody's default bounce condition for an unhandled host message needs confirming when the router port lands). blocked: Prosody's default bounce for an unhandled host message (service-unavailable) — confirm when the component-router error semantics of the xmpp crate land, then capture in a fixture
2. Whether duplicates in `whitelists` reach clients in practice (fact 12 push path). Resolve by capturing a real broadcast after an owner grant. blocked: needs a live capture of a broadcast after an owner grant (duplicate-whitelist question)
