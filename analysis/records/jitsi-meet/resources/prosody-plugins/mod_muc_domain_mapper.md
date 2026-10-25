---
id: jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_domain_mapper.lua
lang: lua
loc: 107
kind: source
priority: 1
target: xmpp
subsystem: xmpp.multitenancy
status: done
decision: port
risk: high
requirements: [R-xs-010, R-xs-011]
touchpoints: ["MUC JID addressing", "conference IQ room attr", "stanza filters", "muc_mapper_domain_base config"]
rust_crates: []
perf_items: 1
tests_to_port: ["tests/prosody/mod_muc_domain_mapper_spec.js"]
fixtures_needed: ["xmpp/multitenancy/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_allowners.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_displayname.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_filter_access.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---
## Purpose

Translates between public MUC JIDs of the form `room@muc.tenant.example.com` and the canonical internal form `[tenant]room@muc.example.com`. This is the multidomain (shard-tenant) addressing layer; every stanza crossing a session passes through it (jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua:1-5, 21-53).

## In the system

It loads on the client VirtualHost and installs two rewriters: a session filter on `stanzas/out` (mod_muc_domain_mapper.lua:55-58) and router hooks for every `message|presence|iq` over `host|bare|full` plus their `pre-` variants on each host (mod_muc_domain_mapper.lua:74-107). All rewrite logic lives in util.lib.lua: `room_jid_match_rewrite` (util.lib.lua:71) and `internal_room_jid_match_rewrite` (util.lib.lua:94) with the subdomain cache at util.lib.lua:43. Every other MUC plugin in this family orders its own filters around it (mod_muc_allowners.lua:146; mod_muc_displayname.lua:5 comment; mod_muc_lobby_rooms.lua:262-263).

## Behavior notes

1. Without `muc_mapper_domain_base` the module disables itself (mod_muc_domain_mapper.lua:8-12).
2. The out filter skips stanzas flagged `skipMapping` and all `s2sout` traffic (mod_muc_domain_mapper.lua:22-24).
3. For iq stanzas it rewrites the `room` attribute of a `<conference>` child before addressing (mod_muc_domain_mapper.lua:28-34).
4. It rewrites `stanza.attr.to` to the internal form with `room_jid_match_rewrite` and `stanza.attr.from` to the public form with `internal_room_jid_match_rewrite` (mod_muc_domain_mapper.lua:35-40).
5. Optionally (`muc_mapper_log_not_allowed_errors`) it logs once per session the `cancel/not-allowed` presence error that marks a gated join (mod_muc_domain_mapper.lua:42-50).
6. The router hooks re-run the same rewrites for stanza router events, so routed stanzas that skip session filters are covered (mod_muc_domain_mapper.lua:74-102).
7. The rewrites resolve the tenant subdomain with a 1000-entry cache (util.lib.lua:43, 305-319).

## Rust design

Do not port as a separate module. The `xmpp` crate owns JID routing natively: make the room registry keyed by `(tenant: Option<String>, node)` and have stanza routing resolve both forms through one function `resolve_room_address(jid) -> RoomKey`. The wire-level rewrite disappears because our router holds typed room keys, but the wire-visible addresses must keep both shapes (public `room@muc.tenant.base` and internal `[tenant]room@muc.base`) for compatibility with stock clients and SIP gateways. The plugin family's hook-order constraints (allowners at -1, displayname at -100) become explicit pipeline stages in the room task.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Resolve the room key once at ingress and carry it on the stanza context | Removes two string rewrites per stanza | medium | Checklist (docs/10-performance-playbook.md#5) items 1-2: upstream rewrites two JID strings per stanza (fact 4) with a cached subdomain split (fact 7). A typed key computed once at routing removes the per-stanza string work at 10k clients (docs/10 gate M5). Gate: stanza replay before and after |

## Tests and fixtures

Port `tests/prosody/mod_muc_domain_mapper_spec.js` (jitsi-meet:tests/prosody/mod_muc_domain_mapper_spec.js). Fixtures in `xmpp/multitenancy/`: a tenant-room join with both address forms on the wire, a conference IQ with a tenant room attr, and a default (no-tenant) room exchange.

## Open questions

1. Which stanza producers set `skipMapping` in-tree. Resolve by grepping the plugin set; it decides if the port needs the same escape hatch. resolved: no in-tree stanza producer sets skipMapping (grep over the plugin set = 0); the escape hatch stays for out-of-tree plugins — keep it in the port
