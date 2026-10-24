---
id: docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_http_health.lua
repo: docker-jitsi-meet
path: prosody/rootfs/prosody-plugins/mod_http_health.lua
lang: lua
loc: 39
kind: source
priority: 2
target: shared
subsystem: xmpp.ops.health
status: done
decision: port
risk: low
requirements: [R-xs-001]
touchpoints: []
rust_crates: [axum]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]"
---
## Purpose

HTTP liveness endpoint for the Prosody container. A GET returns `200 OK` only when every loaded module on every host reports a non-error status; any module in error state flips the whole server to `500 HAS ERRORS` (docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_http_health.lua:27-36).

## In the system

Loaded globally for every `PROSODY_MODE` from the global module list (docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua:132); `module:set_global()` makes it host-independent (mod_http_health.lua:1). No in-repo HEALTHCHECK directive was found in `prosody/Dockerfile` or `docker-compose.yml`, so the consumer is external orchestration (unverified which probe hits it).

## Behavior notes

1. Access control: option `http_health_allow_ips` defaults to `::1` and `127.0.0.1`; an optional `http_health_allow_cidr` extends it. Other source IPs get 403 (docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_http_health.lua:7-17, 23-24).
2. The handler walks `prosody.hosts` and every module's `module.status_type`; a single `error` status yields `500` with body `HAS ERRORS\n` (27-34).
3. Otherwise it returns `200` with body `OK\n`, content type text/plain (36).
4. The route is registered through the standard `module:provides("http")` provider (mod_http_health.lua:19-39) on the configured HTTP port, 5280 by default (docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua:437).

## Rust design

Port as a one-route axum health handler on the `xmpp` crate's admin/ops listener (R-xs-001). State is an `Arc<dyn ModuleHealth>`-style registry: each server module registers a `HealthStatus` enum (`Ok`, `Warn`, `Error`) and the handler scans it. Keep the response contract exactly (`OK\n` / `HAS ERRORS\n`, 200/500, 403 for non-allowed IPs) because orchestrators match on body and status. IP allow-list and optional CIDR check mirror facts 1-2 using the peer address of the request.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache the aggregate health bit instead of scanning all modules per probe | O(1) per probe | low | Checklist item 4 (docs/10-performance-playbook.md#5): probes can arrive at 1 Hz or faster per replica while a full host/module scan allocates and locks; a single AtomicU8 updated on status change answers in constant time. Only worth it if module count grows; harmless now |

## Tests and fixtures

No upstream tests. Port test: register one healthy and one errored fake module, assert 200/500 bodies and the 403 path from a non-allowed IP.

## Open questions

1. The exact URL path Prosody serves for this provider (default `/<module_name>` under the HTTP host, i.e. `/health`); confirm against Prosody's `mod_http` routing convention when the ops listener is built. unverified in this repo. resolved: Prosody's mod_http serves providers at /<module_name> unless default_path is set (reference/prosody/plugins/mod_http.lua:80-118, get_base_path default), so the path is /health as suspected
