---
id: docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua
repo: docker-jitsi-meet
path: prosody/rootfs/defaults/prosody.cfg.lua
lang: lua
loc: 451
kind: config
priority: 2
target: shared
subsystem: xmpp.deployment.global
status: done
decision: replace
risk: low
requirements: [R-xs-001, R-xs-002, R-xs-005, R-xs-008, R-xs-010]
touchpoints: ["XEP-0198 stream management", "XEP-0215 external services", "s2s federation"]
rust_crates: [tokio]
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_http_health.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_certs_s2soutinjection.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_secure_interfaces.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_measure_stanza_counts.lua]]"
---
## Purpose

The server-wide Prosody config: listeners, global module list, rate limits, GC and networking tuning, TURN/STUN advertisement, and the `conf.d/*.cfg.lua` include that pulls in the mode-specific site file (docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua:451).

## In the system

Rendered by the prosody container for every `PROSODY_MODE` (docker-jitsi-meet:prosody/rootfs/etc/s6-overlay/scripts/config:63). `PROSODY_MODE` switches the global module list: `client` adds `private`/`limits`/`version` (prosody.cfg.lua:104-115), `visitors` adds `limits` (117-119), `brewery` adds `firewall` plus `secure_interfaces` and the JVB presence-filter firewall script (133-136, 171-175).

## Behavior notes

1. Always-on global modules: `roster`, `saslauth`, `tls`, `disco`, `admin_shell`, `ping`, `posix`, and `http_health` (docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua:91-132). Optional: `firewall`/`secure_interfaces` (brewery), the s2s set `s2s_bidi`, `certs_s2soutinjection`, `s2sout_override`, `s2s_whitelist` when s2s is enabled (137-142), `external_services` when TURN is configured (143-145), `http_openmetrics` and `measure_stanza_counts` for observability (147-155), plus `GLOBAL_MODULES` env extras (157-159).
2. s2s is enabled only when `ENABLE_VISITORS` or `PROSODY_ENABLE_S2S` is set; otherwise the core `s2s` module is disabled together with `offline` and `register` (prosody.cfg.lua:11, 179-187). Registration is always off (191).
3. Listeners: c2s on `XMPP_PORT` (default 5222, IPv6 optional) (236-241), s2s on 5269 when enabled (243-245), HTTP on `PROSODY_HTTP_PORT` (default 5280, IPv6 optional) (437-442); component and HTTPS port lists are empty (162-163).
4. Networking: `network_backend = "epoll"` with `tcp_backlog = 511` (427-432), DNS via unbound resolvconf (433-435), `trusted_proxies` list for client IP extraction (165-169).
5. Bandwidth limits apply by default: c2s 10 kb/s and s2s 30 kb/s, unless disabled per direction, and never in brewery mode (19-29, 193-209).
6. Runtime tuning is env-driven: incremental or generational LuaGC thresholds (211-226), log level and sink (343-348), optional OpenTelemetry collector endpoint (68-70), optional openmetrics with a CIDR allow-list (350-355).
7. TURN advertisement: `external_services` lists STUN (udp), TURN (per configured transport), and TURNS (tcp) entries with TTL 86400 and either shared-secret (`TURN_CREDENTIALS`, `algorithm = "turn"`) or static username/password (357-420). This is the data `mod_external_services` serves to clients for XEP-0215.
8. Visitor shards: for each entry in `VISITORS_XMPP_SERVER` (`host[:port]`), global `s2sout_override` maps `muc.v$N`, `v$N`, and `polls.v$N` domains to that host with port default `VISITORS_XMPP_PORT + index` (273-293); in non-visitors modes a `s2s_whitelist` entry is generated per shard (284-291).
9. Misc: `c2s_require_encryption` is env-tunable (default on) (1, 233), `s2s_secure_auth = false` (302), custom CA file for outgoing HTTPS (JWT key servers) (444-447), `data_path = /var/lib/prosody/data` (449), arbitrary `GLOBAL_CONFIG` appended verbatim (423-425).

## Rust design

`decision: replace`: the file becomes the default `GlobalConfig` of the `xmpp` crate: listener table (c2s, http/ws, optional s2s), mode enum selecting feature sets, per-connection bandwidth limiters (R-xs-001), and the XEP-0215 external-services table (R-xs-005). The two items worth porting as code, not config: the epoll-style async reactor is native in tokio (drop the tuning knobs), and the visitors `s2sout_override` map becomes a static routing table consulted before DNS (R-xs-008). The mode feature sets must keep parity with facts 1 and 2 so the same binary can serve main, visitors, and brewery deployments.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Use tokio's epoll runtime directly; drop the GC/step tuning surface | No ported config drift; steady latency | low | Checklist item 6 (docs/10-performance-playbook.md#5): upstream tunes the LuaGC because Prosody allocates per stanza; a Rust port has no GC, so these knobs (prosody.cfg.lua:211-226) become dead config. Keep tcp_backlog 511 (429-432) as the listener default |

## Tests and fixtures

No upstream tests (config template). Acceptance lives in the xmpp crate listener tests: c2s bind on 5222, WebSocket/BOSH on 5280, external-services IQ returning the TURN table, and (visitors mode) the s2sout_override routing table.

## Open questions

1. Which module reads `trusted_proxies` to derive `session.ip` for rate limiting; resolve when porting the rate limiter and BOSH/WebSocket connection layer. blocked: the trusted_proxies consumer was not found in the cloned Prosody core (grep core/ = 0 hits; likely the HTTP/BOSH layer or an external module); resolve when porting the rate limiter + connection layer
2. Whether `PROSODY_ENABLE_S2S` without visitors is a supported path in practice (docker-compose does not expose it by default); resolve by grepping the upstream README/env examples. blocked: deployment-practice question; env.example does not advertise PROSODY_ENABLE_S2S for stock deployments — needs the upstream README/compose history (blocked on upstream archaeology)
