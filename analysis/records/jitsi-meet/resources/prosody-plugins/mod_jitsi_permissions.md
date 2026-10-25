---
id: jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_jitsi_permissions.lua
lang: lua
loc: 252
kind: source
priority: 1
target: xmpp
subsystem: xmpp.permissions
status: done
decision: port
risk: medium
requirements: [R-xs-011, R-xs-002, R-xs-010]
touchpoints: ["permissions element (http://jitsi.org/jitmeet) in self-presence", "muc-pre-set-affiliation event", "muc#user status 110"]
rust_crates: [tokio, tracing]
perf_items: 0
tests_to_port: ["tests/prosody/mod_jitsi_permissions_spec.js"]
fixtures_needed: ["muc/permissions/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

Server-authoritative feature permissions. On a moderator's self-presence it injects a `permissions` element into the outgoing presence so the client learns which features the server allows; it also copies the granting moderator's token features onto a participant's session when an owner grant happens, and restores them on revoke (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:1-18, 83-148, 162-228).

## In the system

The module loads only on the main conference MUC component (`<prefix>.<base>` host) and never on a visitor prosody; `mod_muc_meeting_id.lua` auto-loads it (mod_jitsi_permissions.lua:43-49). The client reads the `permissions` element from self-presence and emits `PERMISSIONS_RECEIVED` (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:980-991). The granted-context fields it writes (`granted_jitsi_meet_context_user_id`, `granted_jitsi_meet_context_group_id`) are the fallback identity that `mod_filter_iq_rayo.lua` and `mod_jibri_session.lua` use (mod_filter_iq_rayo.lua:145-151; mod_jibri_session.lua:100-105). The feature map it maintains on the session, `jitsi_meet_context_features`, is the same claim surface `mod_auth_token.lua` fills from the JWT (mod_auth_token record, fact 12).

## Behavior notes

1. Default permissions config `jitsi_default_permissions` lists ten features, all true by default: livestreaming, recording, transcription, outbound-call, create-polls, send-groupchat, send-private-message, flip, live-translation, live-translation-subscribe (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:67-81).
2. The affiliation hook runs on `muc-pre-set-affiliation`. It first marks the target bare JID in `room.send_default_permissions_to`, so the self-presence filter knows a push is expected, then processes the grant (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:230-243).
3. The grant logic skips admins, health-check rooms, missing actors, missing previous affiliation, and actors without token features (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:88-91).
4. Grant rule: any transition into `owner` is a grant, any transition out of `owner` is a revoke, including admin and outcast transitions (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:103-107).
5. Grants resolve every live session of the bare JID but touch only sessions that are occupants of this room or its breakout rooms (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:93-110).
6. On grant the module saves the session's previous features in `pre_grant_jitsi_meet_context_features` (`false` marks no features), copies the actor's features, records the actor's user id and group as the granted identity, and sets `force_permissions_update` (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:111-129).
7. On revoke the module clears the granted identity fields and restores `pre_grant` features; a session that never had a grant loses features only when it has no token (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:130-144).
8. Feature tables are copied per session; sessions never share one table (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:54-65).
9. The outbound filter runs at priority -2, after the domain mapper (0) and after allowners (-1), on `stanzas/out` (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:245-252).
10. The filter touches only non-admin, non-focus self-presence with `muc#user` status 110 on a non-healthcheck room (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:162-182).
11. Injection rule: a session with a token and token features gets no injection; a session becoming `moderator` (item role in the presence) that is marked in `send_default_permissions_to` gets the injection; `force_permissions_update` bypasses both checks (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:184-212).
12. On injection the module fills the session's features from `jitsi_default_permissions` when it has none, clears the mark and the force flag, and appends `<permissions xmlns='http://jitsi.org/jitmeet'>` with one `p name val` child per feature (jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua:212-227).

## Rust design

Port as a MUC hook plus an outbound presence filter stage in the `xmpp` crate (R-xs-011). Types: `FeatureMap = BTreeMap<String, bool>`; session extension `PermissionsState { features: Option<FeatureMap>, pre_grant: Option<FeatureMap>, granted_user_id: Option<String>, granted_group_id: Option<String>, force_update: bool }`; room extension `PendingPermissionPushes: HashSet<BareJid>`. The grant/revoke logic (facts 4-7) is one pure function `apply_affiliation_change(state, actor_features, change) -> Effect` so tests cover it without stanza plumbing. The filter of facts 9-12 becomes a presence serializer step keyed on the typed `FeatureMap`; element order of `p` children must stay unspecified (Lua pairs order is undefined, so clients cannot depend on order).

`feature == false` versus absent stays distinct through `Option<bool>` in the map (fact 6 comment).

## Performance opportunities

none applies. The grant path runs per affiliation change; the filter runs per outgoing presence but does two map checks on the common path and exits.

## Tests and fixtures

Port `tests/prosody/mod_jitsi_permissions_spec.js`. Fixtures under `muc/permissions/`: a moderator join with injected default permissions, a token-with-features join without injection, an owner grant copying actor features and forcing an update, a revoke restoring pre-grant features, and the unrelated-conference isolation of fact 5.

## Open questions

1. Whether the room's breakout rooms share the `send_default_permissions_to` marks (fact 5 says occupant resolution includes own breakout rooms through `get_occupant_by_real_jid`). Resolve against `mod_muc_breakout_rooms.lua` during the breakout pass. blocked: breakout-room permission sharing — resolve against mod_muc_breakout_rooms at the permissions port
