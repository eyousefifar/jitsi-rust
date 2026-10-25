---
id: jitsi-meet:resources/prosody-plugins/mod_muc_allowners.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_allowners.lua
lang: lua
loc: 179
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.affiliation
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-022]
touchpoints: ["MUC presence (status 110)", "MUC#user item", "muc#admin affiliation IQ", "allowner_issuers config"]
rust_crates: []
perf_items: 1
tests_to_port: ["tests/prosody/mod_muc_allowners_spec.js"]
fixtures_needed: ["muc/allowners/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_av_moderation_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
---
## Purpose

Gives every participant the `owner` affiliation in non-moderated ("allowners") rooms, and protects that state. It advertises `jitsiMetadata.allownersEnabled`, promotes joiners to owner, suppresses the intermediate `participant` presence burst, and blocks affiliation revocation IQs (jitsi-meet:resources/prosody-plugins/mod_muc_allowners.lua:1-36, 152-179).

## In the system

It loads on the main MUC component. `room_metadata` writes `jitsiMetadata` before this module (hook priority -2, comment at mod_muc_allowners.lua:36); `mod_av_moderation_component` hooks occupant join after allowners (analysis record of mod_av_moderation_component, fact 10). `mod_muc_displayname` shares the `moderators/joining_moderator_participants` resource to know who is mid-promotion (mod_muc_allowners.lua:27; mod_muc_displayname.lua:46-48). Auth claims come from `session.auth_token` set by the JWT backend (mod_auth_token record, fact 12). Helpers: `is_moderated`, `is_admin`, `is_healthcheck_room`, `room_jid_match_rewrite`, `presence_check_status` from util.lib.lua:538, 769, 378, 71, 512.

## Behavior notes

1. On `muc-room-created` (priority -2) it sets `room.jitsiMetadata.allownersEnabled = not is_moderated(room.jid)` (mod_muc_allowners.lua:29-36).
2. On `muc-occupant-pre-join` (priority 2) it marks the bare JID in `joining_moderator_participants` unless the room is healthcheck or the user is a server admin (mod_muc_allowners.lua:38-43, 69).
3. In moderated rooms the promotion requires a JWT that matches the room: a token must exist, `jitsi_meet_room` must equal the room name or `*`, and `jitsi_meet_domain` must equal the tenant subdomain or `*` (mod_muc_allowners.lua:45-66).
4. On `muc-occupant-joined` (priority 2) a marked participant is promoted with `room:set_affiliation(true, bare_jid, 'owner')` and the mark clears (mod_muc_allowners.lua:72-82).
5. On `room_has_host` (priority 1) it rejects the host arrival for moderated rooms without a tenant when `allowner_issuers` is set and the token issuer is not in the set, by returning false (mod_muc_allowners.lua:84-97).
6. An outbound stanza filter (priority -1, after the domain mapper at 0) drops self-presence with status 110 and `MUC#user` item presences for or about a participant that is mid-promotion, so clients see only the final owner presence (mod_muc_allowners.lua:101-146).
7. The same filter clears a stale mark when the promotion presence errors (mod_muc_allowners.lua:119-123).
8. Unless `allowners_disable_revoke_owners` is set, an `iq-set` on `muc#admin` that sets affiliation `none`, `outcast`, or `member` in a non-moderated room is answered `auth/forbidden` (mod_muc_allowners.lua:153-178).
9. `config-reloaded` reloads the options (mod_muc_allowners.lua:19-22, 99).

## Rust design

Port as an affiliation policy stage in the `xmpp` crate MUC room task (R-xs-010). State per room: `allowners_enabled: bool` copied into room metadata at create. Replace the shared Lua table with a `HashSet<BareJid>` of in-flight promotions owned by the room actor; the displayname port reads it through the same room state, not a global. The presence suppression of fact 6 becomes a filter in the room broadcast path that runs after domain mapping and before delivery. The affiliation IQ guard of fact 8 runs in the room's admin-IQ handler before Prosody-equivalent logic.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Suppress the pre-promotion presence burst at the room broadcast, not per session filter | Removes one full-room presence fan-out per join | low | Checklist (docs/10-performance-playbook.md#5) item 2: upstream builds the `participant` presence set, sends it, then the owner presence; at a 100-person join storm (docs/10 gate M5) each join costs 2N deliveries. Fanning out once halves it. Gate: count presence deliveries per join before and after |

## Tests and fixtures

Port `tests/prosody/mod_muc_allowners_spec.js` (jitsi-meet:tests/prosody/mod_muc_allowners_spec.js). It checks promotion, the suppressed intermediate presence, and revoke rejection. Fixtures in `muc/allowners/`: a join presence sequence (110 suppressed), an owner IQ rejection, and an allowners-enabled disco/metadata capture.

## Open questions

1. Whether any deployment sets `allowner_issuers`, which changes fact 5 into a hard failure. Resolve by grepping deployment configs. blocked: deployment survey: any allowner_issuers users (docker-jitsi-meet templates)
2. The exact client-visible presence order in a mixed allowners plus AV-moderation room. Resolve by capturing a real two-client join. blocked: needs a two-client join capture for presence order in mixed allowners+AV-moderation rooms
