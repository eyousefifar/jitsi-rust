---
id: docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua
repo: docker-jitsi-meet
path: prosody/rootfs/defaults/conf.d/brewery.cfg.lua
lang: lua
loc: 37
kind: config
priority: 2
target: shared
subsystem: xmpp.deployment.brewery
status: done
decision: replace
risk: low
requirements: [R-xs-002, R-xs-003, R-xs-010, R-xs-011]
touchpoints: ["XEP-0198 stream management"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_hide_all.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_filter_access.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_trace.lua]]"
---
## Purpose

Site config for Prosody "brewery" mode: the small XMPP server that only the JVB brewery clients log into. It declares one auth VirtualHost and one internal MUC component (`muc.jvb.meet.jitsi`) where JVB instances publish presence (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua:1-37).

## In the system

The prosody container entrypoint selects this file when `PROSODY_MODE=brewery` (docker-jitsi-meet:prosody/rootfs/etc/s6-overlay/scripts/config:47-62) and renders both this file and the global `prosody.cfg.lua`; the global file ends with `Include "conf.d/*.cfg.lua"` (docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua:451). JVB connects with username `jvb` against `auth.jvb.meet.jitsi` and joins the internal MUC (docker-jitsi-meet:docker-compose.yml:449-450, 531-532; brewery.cfg.lua:1-9). `muc_filter_whitelist` restricts the MUC to senders from the auth domain (brewery.cfg.lua:34).

## Behavior notes

1. Admins are `focus` and the JVB user on `JVB_XMPP_AUTH_DOMAIN`; no other accounts exist (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua:6-9).
2. The auth vhost uses `internal_hashed` authentication, TLS certs from the config dir, and SMACKS with `smacks_hibernation_time = 15` (brewery.cfg.lua:13-22).
3. The internal MUC component enables `muc_hide_all`, `muc_filter_access`, and `trace` when `ENABLE_TRACING` is set (brewery.cfg.lua:24-31).
4. The MUC uses memory storage, a 10000-room cache, no room locking, and public JIDs by default (brewery.cfg.lua:32-36).
5. Plugin search paths include the custom and contrib directories (brewery.cfg.lua:11).

## Rust design

This is a deployment template, not code, so `decision: replace`: the Lua/template file becomes typed server configuration in the `xmpp` crate. The port needs a `ServerConfig` with the pieces this file proves are required for brewery mode: per-mode virtualhost/component lists, `internal_hashed` password accounts (R-xs-002), SMACKS hibernation per vhost (R-xs-003), MUC with hidden rooms, filter access by sender domain, in-memory storage, and bounded room cache (R-xs-010, R-xs-011). A `mode: Brewery` enum mirrors `PROSODY_MODE` selection (docker-jitsi-meet:prosody/rootfs/etc/s6-overlay/scripts/config:39-62).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Config file, no data path. The MUC cache size 10000 (brewery.cfg.lua:33) becomes a capacity bound in the Rust MUC map, a design constant rather than an optimization |

## Tests and fixtures

None in the worklist; config parity is covered by the xmpp crate's integration tests for internal MUC plus SMACKS on an auth-only vhost. Fixture: a JVB brewery presence stanza against `muc.jvb.meet.jitsi`.

## Open questions

1. Whether `muc_filter_access` whitelist semantics (block all non-whitelisted domains, or only certain stanza types) matter to the JVB port; resolve when reading `mod_muc_filter_access.lua`. resolved: mod_muc_filter_access.lua is in the corpus: analysis/records/jitsi-meet/resources/prosody-plugins/mod_muc_filter_access.md documents the whitelist semantics (with spec); the JVB-side concern reduces to the config flag this file sets
