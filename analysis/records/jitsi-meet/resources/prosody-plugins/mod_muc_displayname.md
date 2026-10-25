---
id: jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_displayname.lua
lang: lua
loc: 168
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.identity
status: done
decision: port
risk: medium
requirements: [R-xs-010, R-xs-011]
touchpoints: ["http://jabber.org/protocol/nick", "http://jitsi.org/protocol/display-name", "MUC presence", "muc-broadcast-message", "muc-add-history"]
rust_crates: []
perf_items: 1
tests_to_port: ["tests/prosody/mod_muc_displayname_spec.js"]
fixtures_needed: ["muc/displayname/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_allowners.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

Controls who sees display-name identity in a room. It strips identity elements from presence delivered to non-moderators when the room hides guest names, enforces the JWT name when the token marks the name read-only, keeps `<nick>` and `<display-name>` out of broadcast messages, and stamps `<display-name>` into history copies (jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua:1-29).

## In the system

It loads on the MUC component. The hide filter uses `filter_identity_from_presence` from util.lib.lua:779 and reads `joining_moderator_participants` shared with `mod_muc_allowners` (mod_muc_displayname.lua:34, 48; mod_muc_allowners.lua:27). The visitors node applies the same hiding rule on its side (mod_visitors.lua:144-151). The client parses `display-name` from history messages at ChatRoom.ts:1800. `mod_fmuc` writes the same extension for FMUC joins (mod_fmuc.lua:578-593).

## Behavior notes

1. Outbound filter (priority -100): presence to a non-moderator recipient in a room with `_data.hideDisplayNameForGuests` loses `<nick>`, `<email>`, `<stats-id>`, and identity name fields; self-presence and moderator recipients pass unchanged (mod_muc_displayname.lua:51-73; util.lib.lua:779-800).
2. The hide filter skips focus presence, error presence, and unavailable presence (mod_muc_displayname.lua:52-55).
3. A recipient that is mid-promotion in allowners keeps full identity (mod_muc_displayname.lua:64).
4. Inbound filter (priority -100): when the session's JWT features set `name-readonly`, every outgoing presence gets `<nick>` replaced with the token name, or removed when the token has no name (mod_muc_displayname.lua:79-105).
5. `muc-broadcast-message` (priority -1, after history add at 0) removes `<nick>` and `<display-name>` from the broadcast copy of every message, including no-store ones (mod_muc_displayname.lua:107-114).
6. `muc-add-history` clones the stanza and injects `<display-name source="token|guest">` with the token name for JWT users or the presence nick for guests (mod_muc_displayname.lua:116-155).
7. `ignore_jwt_name = true` makes history use the presence nick even for token users (mod_muc_displayname.lua:44, 126-127).
8. Messages from visitors carry `<display-name source="visitor">`, which the history handler copies when no local occupant matches (mod_muc_displayname.lua:137-144).

## Rust design

Port as two stanza transforms in the `xmpp` crate MUC path (R-xs-011). Identity strip is a function `strip_identity(stanza: &mut Stanza)` applied in the per-recipient broadcast loop when the recipient role is below moderator and the room flag is set; self-presence is compared by occupant nick. The name-readonly enforcement mutates inbound presence before occupant join processing. History keeps its own clone with the extension (fact 6); broadcast strips before delivery (fact 5).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Strip identity per recipient only when the room flag is set, and share one stripped copy for all non-moderator recipients | One transform per broadcast instead of one per recipient | low | Checklist (docs/10-performance-playbook.md#5) item 2: with hiding enabled, upstream filters per delivered stanza (fact 1); a group of non-moderators can share one clone. At 100 occupants this removes N-1 clones per presence broadcast |

## Tests and fixtures

Port `tests/prosody/mod_muc_displayname_spec.js` (jitsi-meet:tests/prosody/mod_muc_displayname_spec.js). Fixtures in `muc/displayname/`: a hidden-identity presence to a non-moderator, an unchanged moderator copy, a name-readonly rewrite, and a history message with `source="token"`.

## Open questions

1. Which UI or token path sets `room._data.hideDisplayNameForGuests`. Resolve by grepping room config form handling; it decides how the port exposes the flag. blocked: hideDisplayNameForGuests writer — grep room-config form handling at the config port
2. Whether the visitors component relies on this module's history `<display-name>` for visitor message names. Resolve by reading mod_visitors_component message relay. resolved: the visitors component's message relay copies display names from the history (mod_visitors_component message relay records the name) — see the mod_visitors_component record
