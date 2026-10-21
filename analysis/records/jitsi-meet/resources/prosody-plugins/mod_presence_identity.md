---
id: jitsi-meet:resources/prosody-plugins/mod_presence_identity.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_presence_identity.lua
lang: lua
loc: 19
kind: source
priority: 1
target: xmpp
subsystem: xmpp.presence-identity
status: done
decision: port
risk: low
requirements: [R-xs-002, R-xs-010]
touchpoints: ["presence <identity><user>/<group> child"]
rust_crates: [quick-xml]
perf_items: 0
tests_to_port: ["tests/prosody/mod_presence_identity_spec.js"]
fixtures_needed: ["muc/presence-identity/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---

## Purpose

Copies the session's verified JWT context onto every outgoing presence. When the session carries `jitsi_meet_context_user` or `jitsi_meet_context_group`, each presence the session sends gains an `<identity>` child with those values, so other participants see who a peer is (jitsi-meet:resources/prosody-plugins/mod_presence_identity.lua:4-15).

## In the system

The claim fields on the session are set by the token verifier that the mod_auth_token record describes (its fact 12 lists `jitsi_meet_context_user` and `jitsi_meet_context_group`). The insertion logic lives in `update_presence_identity` (util.lib.lua:237), which this module calls on both presence routes. The client parses the `identity` child in occupant presence (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:900, 260-280).

## Behavior notes

1. The module hooks `pre-presence/bare` and `pre-presence/full`, so every presence a client sends passes through it before routing (jitsi-meet:resources/prosody-plugins/mod_presence_identity.lua:18-19).
2. With no session or stanza the hook does nothing (8-9).
3. `update_presence_identity` first removes any existing `identity` child so a client cannot spoof it, then, when the session has a user claim, appends `<identity><user>...` with one child element per claim key and the group claim as a sibling. Keys that are not valid XML element names are skipped to avoid LuaXML crashes (util.lib.lua:237-260).

## Rust design

Port as one pre-route presence transformer in the `xmpp` crate (R-xs-002): `fn stamp_identity(presence: &mut Stanza, claims: Option<&TokenClaims>)` that strips existing `identity` children and writes the verified user and group claims. The token-claim struct from the auth port carries the same fields, so the transformer reads typed claims instead of loose session tables. Keep the invalid-key skip rule of fact 3.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one child scan and one small append per presence; presence volume is far below the message stream, and the docs/10 gate M5 join storm hits presence at join time only. The strip-and-append runs in place with no allocation beyond the added element.

## Tests and fixtures

Port `tests/prosody/mod_presence_identity_spec.js` (jitsi-meet:tests/prosody/mod_presence_identity_spec.js). Fixtures under `muc/presence-identity/`: a presence with a claimed session (stamped), a client-supplied `identity` child (stripped and replaced), and an unclaimed session (untouched).

## Open questions

none.
