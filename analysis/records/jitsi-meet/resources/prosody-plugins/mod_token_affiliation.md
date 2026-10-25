---
id: jitsi-meet:resources/prosody-plugins/mod_token_affiliation.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_token_affiliation.lua
lang: lua
loc: 86
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: medium
requirements: [R-xs-002, R-xs-010, R-xs-012]
touchpoints: ["MUC affiliation (http://jabber.org/protocol/muc#user)", "muc-occupant-pre-join"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: ["tests/prosody/mod_token_affiliation_spec.js", "tests/prosody/lua/mod_token_affiliation_spec.lua"]
fixtures_needed: ["muc/affiliation/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
---
## Purpose

Grants MUC affiliation from JWT claims before a join completes. Occupants whose `context.user` claims say owner/moderator/teacher or `moderator: true` become `owner` (and thus role `moderator`); every other authenticated occupant becomes `member`. The write happens in `muc-occupant-pre-join`, so the first presence broadcast already carries the right role (jitsi-meet:resources/prosody-plugins/mod_token_affiliation.lua:1-15, 51-86).

## In the system

It reads `session.jitsi_meet_context_user`, which `token/util.lib.lua` copied from the verified token (token/util.lib.lua:409-411). It runs on the conference MUC component between the lobby bypass plugins (priority -3) and the lobby gate (-4) / Prosody members-only check (-5) (mod_token_affiliation.lua:47-51). Originally imported from the jitsi-contrib plugin set (mod_token_affiliation.lua:17-18).

## Behavior notes

1. Affiliation mapping: `context.user.affiliation` in {owner, moderator, teacher} or `context.user.moderator` equal to true or "true" gives `owner`; any other authenticated session gets `member`; a session without `auth_token` gets nothing (mod_token_affiliation.lua:28-45).
2. Health-check rooms and server admins are skipped entirely (mod_token_affiliation.lua:53-57).
3. When the room is members-only (lobby active), the module proceeds only if the occupant already holds a non-none affiliation, or the join stanza carries the room password in the MUC `<x>` element; otherwise it returns and lets the lobby gate block the join (mod_token_affiliation.lua:63-74).
4. `room:set_affiliation(true, bare_jid, affiliation)` persists the affiliation on the room's member list; an owner grant also sets `occupant.role = "moderator"` directly (mod_token_affiliation.lua:81-84).
5. Hook priority -3.5 places the module after lobby-bypass (which may grant affiliation at -3) so the token-derived value can upgrade it (mod_token_affiliation.lua:47-51).

## Rust design

Port as a pre-join middleware in the `xmpp` crate's MUC join pipeline (R-xs-010, R-xs-012), ordered explicitly against the lobby and members-only stages: bypass plugins, then this module, then lobby gate, then members-only. Input is the typed session claims (`TokenClaims.context_user` from the auth layer, R-xs-002); output is `Affiliation::Owner` plus `Role::Moderator`, or `Affiliation::Member`. Keep the password-bypass check of fact 3: parse the join `<x>` password and compare against the room secret before deferring to the lobby.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one claim-table read and one affiliation write per join; no per-message cost. At the docs/10 gate M5 join storm this is dominated by JWT verification upstream of it.

## Tests and fixtures

Port both `tests/prosody/mod_token_affiliation_spec.js` (integration over real Prosody) and `tests/prosody/lua/mod_token_affiliation_spec.lua` (busted unit test of the mapping) (jitsi-meet:tests/prosody/). Fixtures under `muc/affiliation/`: the first presence broadcast of an owner-by-token join and of a member join, plus a members-only join with password bypass.

## Open questions

1. Whether `set_affiliation(true, ...)` (true = no broadcast) plus the direct role write produces the same wire presence as Prosody's own affiliation-change path. Resolve by reading Prosody's `mod_muc` set_affiliation semantics when porting the MUC core. blocked: wire-presence parity of set_affiliation(true,...)+direct role write vs Prosody's own path — cite plugins/muc/mod_muc.lib.lua affiliation handling at the port
