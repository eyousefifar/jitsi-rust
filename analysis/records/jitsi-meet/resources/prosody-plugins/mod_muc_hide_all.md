---
id: jitsi-meet:resources/prosody-plugins/mod_muc_hide_all.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_hide_all.lua
lang: lua
loc: 33
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.policy
status: done
decision: port
risk: low
requirements: [R-xs-004, R-xs-010]
touchpoints: ["disco#items", "disco#info", "XEP-0045 room discovery"]
rust_crates: []
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_hide_all_spec.js"]
fixtures_needed: ["muc/disco/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---

## Purpose

Hides every MUC room on the component from room enumeration. Rooms stay joinable by full JID but never appear in disco listings, so external clients cannot list the room set (jitsi-meet:resources/prosody-plugins/mod_muc_hide_all.lua:1-4).

## In the system

It loads under the MUC component and uses `util.get_room_from_jid` (mod_muc_hide_all.lua:9-10; util.lib.lua:130). Room creation goes through the `muc-room-pre-create` hook at priority -1 (mod_muc_hide_all.lua:12-14). The disco hooks replace Prosody's default handling at priority 1, above Prosody's -2 (mod_muc_hide_all.lua:32).

## Behavior notes

1. Every new room is marked hidden at creation with `room:set_hidden(true)` (mod_muc_hide_all.lua:12-14).
2. For disco#info addressed to an existing room, a sender that is not an occupant (matched by real JID) gets `auth/forbidden` and the handler stops Prosody's reply (mod_muc_hide_all.lua:20-29).
3. For a nonexistent room the handler passes through so Prosody answers `item-not-found` (mod_muc_hide_all.lua:31).
4. Occupants still receive room disco#info, which the client needs for `muc#roominfo` fields (fact 2 pass-through branch; mod_muc_hide_all.lua:25-30).

## Rust design

In the `xmpp` crate MUC service: a `hidden` flag set on room creation, honored by the disco#items enumerator, plus a disco#info guard that requires occupant membership before answering. Error mapping: forbidden for existing rooms, item-not-found otherwise (facts 2-3).

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): two hooks per disco request and one flag per room create. Disco load is per client join, not per stanza. The occupant check is one map lookup.

## Tests and fixtures

Port `tests/prosody/mod_muc_hide_all_spec.js` (jitsi-meet:tests/prosody/mod_muc_hide_all_spec.js). Fixtures in `muc/disco/`: disco#items with an empty result, disco#info from an occupant, disco#info from a non-occupant with the forbidden error.

## Open questions

none.
