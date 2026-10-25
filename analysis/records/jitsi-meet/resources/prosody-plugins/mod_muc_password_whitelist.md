---
id: jitsi-meet:resources/prosody-plugins/mod_muc_password_whitelist.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_password_whitelist.lua
lang: lua
loc: 62
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.password-whitelist
status: done
decision: port
risk: low
requirements: [R-xs-010]
touchpoints: ["MUC join <x xmlns='http://jabber.org/protocol/muc'><password>"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_password_whitelist_spec.js"]
fixtures_needed: ["muc/password-whitelist/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_flip.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Lets clients from whitelisted domains join password-protected MUC rooms without knowing the password. On a matching join it injects the room's current password into the join stanza, so Prosody's normal MUC password check passes transparently (jitsi-meet:resources/prosody-plugins/mod_muc_password_whitelist.lua:1-6).

## In the system

The hook runs on `muc-occupant-pre-join` at priority -7: after the lobby check (-4) and members-only check (-5), before the MUC password check (-20) (jitsi-meet:resources/prosody-plugins/mod_muc_password_whitelist.lua:56). The same password-injection idiom appears in `mod_muc_lobby_rooms.lua:620-624` (lobby access grants) and `mod_muc_flip.lua:93`. The whitelist option `muc_password_whitelist` is a Prosody option set, reloaded live on `config-reloaded` (9, 59-62).

## Behavior notes

1. The sender JID splits into user, domain, resource; a JID with no user part (a bare domain or component JID) skips the whitelist path entirely (jitsi-meet:resources/prosody-plugins/mod_muc_password_whitelist.lua:17-22).
2. With no `muc_password_whitelist` option set, the module does nothing (24-26).
3. The whitelist matches either the full `user@domain` or the bare `domain`; on a match the injection runs (27-29).
4. The module finds the join `<x xmlns='http://jabber.org/protocol/muc'>` child or creates it (31-34). It removes any existing `password` child first, because `:text()` appends instead of replacing, then appends `<password>` with `room:get_password()` (36-53).
5. If the room has no password, the injected value is the empty string; the standard check then compares against that (unverified; depends on Prosody's `muc-password` check semantics for empty text).

## Rust design

Port as one pre-join gate in the `xmpp` crate MUC join pipeline (R-xs-010). Config: `password_whitelist: HashSet<JidDomainOrUser>` with live reload. Behavior: `fn inject_password(room: &Room, join: &mut JoinStanza, from: &Jid)` that clears existing password children and writes `room.password` when the sender matches the whitelist. Order in the join pipeline must stay: lobby (-4), members-only (-5), this (-7), password check (-20), so a whitelisted client still fails a members-only or lobby gate first. Keep the empty-password case of fact 5 observable in a test rather than guessing.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the work is one JID split, one set lookup, and one child edit per join of a whitelisted client; joins are already the rare path next to the message stream, and the docs/10 gate M5 join storm of 500/s still makes this microseconds.

## Tests and fixtures

Port `tests/prosody/mod_muc_password_whitelist_spec.js` (jitsi-meet:tests/prosody/mod_muc_password_whitelist_spec.js). Fixtures under `muc/password-whitelist/`: a protected-room join from a whitelisted domain, from a whitelisted full JID, from an unlisted domain, and a join that already carries a password child.

## Open questions

1. Prosody's behavior when the injected password text is empty because the room has no password (fact 5). Resolve from the Prosody MUC password check when the join pipeline port lands. resolved: Prosody core is in the clone: an empty password short-circuits the muc password check before the callback (plugins/muc/password.lib.lua), so the injected empty text is a no-op — cite the core at the join-pipeline port
