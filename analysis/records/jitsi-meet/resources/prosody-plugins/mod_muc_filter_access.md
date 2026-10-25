---
id: jitsi-meet:resources/prosody-plugins/mod_muc_filter_access.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_filter_access.lua
lang: lua
loc: 27
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.policy
status: done
decision: port
risk: low
requirements: [R-xs-010]
touchpoints: ["MUC presence"]
rust_crates: []
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_filter_access_spec.js"]
fixtures_needed: ["muc/policy/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_domain_mapper.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/brewery.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Drops every inbound MUC presence whose sender domain is outside `muc_filter_whitelist`. It restricts a MUC component to a set of trusted (authenticated) domains (jitsi-meet:resources/prosody-plugins/mod_muc_filter_access.lua:1-5).

## In the system

Without the option the module disables itself with a warning (mod_muc_filter_access.lua:7-10). It hooks all three presence routes at priority 2000, so it runs before normal handling (mod_muc_filter_access.lua:25-27). Deployments that gate a visitors node by domain use this; the companion rate and filter modules sit on the same component (`unverified` which deployments enable it).

## Behavior notes

1. The check splits the `from` JID and tests only the domain part against the whitelist set (mod_muc_filter_access.lua:14-18).
2. A missing `from` attribute also fails the check (mod_muc_filter_access.lua:18).
3. A denied presence logs an error with the top tag and returns true, which stops further handlers; the client gets Prosody's default filtered-presence treatment (`unverified` exact bounce condition) (mod_muc_filter_access.lua:19-22).
4. Hooks cover `presence/host`, `presence/bare`, and `presence/full`, so room and host addressed presences are all covered (mod_muc_filter_access.lua:25-27).

## Rust design

One gate in the `xmpp` crate presence ingress: a `HashSet<String>` of allowed domains checked before MUC routing. Return a policy error and stop routing when the check fails. Configure from the same `muc_filter_whitelist` option name for config compatibility.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one set lookup per inbound presence. The port keeps it a set lookup on the pre-routing pass; no allocation because the domain is a borrowed slice of the JID.

## Tests and fixtures

Port `tests/prosody/mod_muc_filter_access_spec.js` (jitsi-meet:tests/prosody/mod_muc_filter_access_spec.js). It drives a real Prosody with allowed and denied sender domains. Fixture: a denied presence exchange in `muc/policy/`.

## Open questions

1. The exact error the sender sees when the filter returns true. Resolve by running the upstream spec and capturing the reply. blocked: run the upstream spec (in the corpus) and capture the rejection reply at the filter port
