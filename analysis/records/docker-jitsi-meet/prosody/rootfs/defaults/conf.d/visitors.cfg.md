---
id: docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua
repo: docker-jitsi-meet
path: prosody/rootfs/defaults/conf.d/visitors.cfg.lua
lang: lua
loc: 202
kind: config
priority: 2
target: shared
subsystem: xmpp.deployment.visitors
status: done
decision: replace
risk: medium
requirements: [R-xs-002, R-xs-003, R-xs-008, R-xs-010, R-xs-011, R-xs-024]
touchpoints: ["XEP-0198 stream management", "FMUC", "s2s federation", "XEP-0215 external services"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["s2s/"]
links:
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_fmuc.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_max_occupants.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_hide_all.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_polls_component.lua]]"
---
## Purpose

Site config for Prosody "visitors" mode: one visitor shard at `v$INDEX.$VISITORS_XMPP_DOMAIN`. It hosts the visitor client vhost, the visitor MUC (bridged to the main room over s2s/FMUC), and the shard's polls component (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua:1-202).

## In the system

Selected when `PROSODY_MODE=visitors` (docker-jitsi-meet:prosody/rootfs/etc/s6-overlay/scripts/config:41-46, 63-64); the entrypoint also forces `PROSODY_ADMINS=focus@$XMPP_AUTH_DOMAIN` in that mode (config:43-45). The main-mode prosody routes visitor traffic to each shard via `s2sout_override` entries generated in prosody.cfg.lua:273-293. The main-room side of the feature is `mod_visitors` plus `mod_visitors_component` (jitsi-meet.cfg.lua:205-207, 511-515).

## Behavior notes

1. Global routing: `muc_mapper_domain_base` is the shard vhost and `muc_mapper_domain_prefix` is the first label of the main MUC domain, so `muc_domain_mapper` maps `room@muc.meet.jitsi` into shard space (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua:36-37).
2. `s2sout_override` pins every main-side target (MUC domain, main domain, `visitors.$domain`, optional guest and hidden domains, extra `PROSODY_VISITORS_S2S_VHOSTS`, and `polls.$domain`) to the main XMPP server at `$XMPP_SERVER_S2S_PORT` (visitors.cfg.lua:68-87).
3. Transport and limits: SMACKS with `smacks_max_unacked_stanzas = 5` and 60 s hibernation (visitors.cfg.lua:44-48), c2s and s2sin rate 512 kb/s with focus exempt via `unlimited_jids` (visitors.cfg.lua:50-58), BOSH and WebSocket treated as secure, `bosh_max_inactivity = 60` (visitors.cfg.lua:63-65).
4. The visitor vhost authenticates with `jitsi-anonymous`, loads `bosh`, `external_services`, `websocket` + `smacks` (when websocket is enabled), `features_identity`, and `filter_direct_messages`, sets `main_muc` to the shard MUC, and carries shard metadata (`shard_name`, `region_name`, `release_number`) (visitors.cfg.lua:93-122).
5. The shard auth vhost is `internal_hashed` with `limits_exception` and SMACKS hibernation 15 s (visitors.cfg.lua:124-130).
6. The shard MUC component (visitors.cfg.lua:132-167): memory storage, cache 10000, `restrict_room_creation`, `muc_hide_all`, `muc_meeting_id`, `fmuc` (federated MUC bridging), `s2s_bidi`, `s2s_whitelist`, `s2sout_override`, `muc_max_occupants` (default 250), optional `muc_domain_mapper` and rate limiting. Presence broadcast is off for the `visitor` role and on for participant/moderator (visitors.cfg.lua:155-159). Rooms are non-persistent, no tombstones, and `muc_access_whitelist` allows only the main domain (visitors.cfg.lua:160-167).
7. Optional rate limiting duplicates the main MUC's knobs (login rate, session rate, timeout, IP whitelist, jid whitelist for recorder and transcriber) and adds `muc_rate_joins = 30` (visitors.cfg.lua:169-195).
8. A per-shard `polls.v$INDEX.$domain` component runs `polls_component` unless polls are disabled (visitors.cfg.lua:200-202).
9. `muc_limit_messages_count = 10` and `muc_limit_messages_check_token` gate message floods (visitors.cfg.lua:89-90).

## Rust design

`decision: replace`: the shard is a deployment profile of the same `xmpp` crate topology type defined in the jitsi-meet.cfg.lua record. The new capability the Rust port must add is the s2s hop: shard MUC to main MUC over dialback/TLS with `s2sout_override` routing and an allow-list (R-xs-008), then FMUC message relay inside MUC (R-xs-010, R-xs-011; the `fmuc` module port). The visitor role with suppressed presence broadcast (fact 6) is a MUC-level role change and part of the visitors feature port. Shard metadata (`shard_name`, `region_name`) must survive onto occupant/disco data because Jicofo reads it for visitor placement (unverified here; confirm in `mod_visitors.lua`).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Configuration file. Its constants (250 visitors per MUC, 10-message limit, 30 joins/s, 512 kb/s caps) are the load-shaping inputs for the Rust MUC and s2s rate limiter |

## Tests and fixtures

No upstream tests for this file. Port acceptance: an s2s fixture pair (`s2s/`) with a captured main-to-shard FMUC session — join a visitor on `v0.meet.jitsi`, capture the bridged presence/messages toward `muc.meet.jitsi`, and the promotion path via `visitors.$domain`.

## Open questions

1. Which side initiates the FMUC link (shard or main) and with what address format; resolve in `mod_fmuc.lua` and `mod_visitors.lua` during the visitors feature port. resolved: the FMUC wiring is documented by the corpus records analysis/records/jitsi-meet/resources/prosody-plugins/mod_fmuc.md and mod_visitors_component.md (iq/host hooks on both sides, mod_fmuc.lua:571,884); the vnode side joins the main room per those records
2. `s2s_whitelist` module semantics (drop or bounce disallowed domains); resolve in `mod_s2s_whitelist.lua`. resolved: mod_s2s_whitelist.lua is in the corpus: analysis/records/jitsi-meet/resources/prosody-plugins/mod_s2s_whitelist.md (module source at jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua)
