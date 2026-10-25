---
id: jitsi-meet:resources/prosody-plugins/mod_certs_s2soutinjection.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_certs_s2soutinjection.lua
lang: lua
loc: 23
kind: source
priority: 1
target: xmpp
subsystem: xmpp.s2s.tls
status: done
decision: port
risk: high
requirements: [R-xs-008]
touchpoints: ["s2s-check-certificate event", "s2sout_override config"]
rust_crates: [tokio-rustls]
perf_items: 0
tests_to_port:
  - "tests/prosody/lua/mod_certs_s2soutinjection_spec.lua"
fixtures_needed: ["s2s/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]]]"
---
## Purpose

Global module that skips X.509 certificate validation for server-to-server connections whose destination is pinned by configuration (`s2s_connect_overrides` or `s2sout_override`). It exists because injected s2s connections for visitor federation point at internal servers that present no certificate matching the remote domain (jitsi-meet:resources/prosody-plugins/mod_certs_s2soutinjection.lua:1-23).

## In the system

It pairs with `mod_s2sout_override`, which redirects the outbound connection to a configured `tcp://host:port` address (jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua:1-20). The visitors deployment sets `s2sout_override` for the main domain, the main MUC domain, and each visitor vhost (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua:67-77), and loads this module globally (docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua:139).

## Behavior notes

1. The module reads `s2s_connect_overrides` first, falling back to `s2sout_override` (jitsi-meet:resources/prosody-plugins/mod_certs_s2soutinjection.lua:5-9).
2. It wraps the `s2s-check-certificate` event. When the connecting session's host has a configured override, it sets `session.cert_chain_status = 'valid'` and `session.cert_identity_status = 'valid'` and returns true, which short-circuits Prosody's certificate checks for that session (jitsi-meet:resources/prosody-plugins/mod_certs_s2soutinjection.lua:11-23).
3. Hosts without an override keep normal validation; the wrapper returns nil and the original handlers run (jitsi-meet:resources/prosody-plugins/mod_certs_s2soutinjection.lua:14-19).

## Rust design

Port only with s2s support in the `xmpp` crate (R-xs-008, which starts without s2s). Design: the outbound s2s connector takes a `pinned_hosts: HashSet<String>` built from the same override config. For a pinned host the TLS connector skips name and chain verification and records `TlsPolicy::PinnedByConfig` on the session; for all other hosts it runs standard verification. This keeps the upstream observable outcome (fact 2) while making the bypass explicit in types.

Do not widen the bypass: the check keys on exact host equality only (fact 2). Log every skipped validation at warn level; upstream logs nothing here, and the Rust port should stay auditable.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the code runs once per s2s connection setup. One hash-set lookup per connection, no per-packet work.

## Tests and fixtures

Port `tests/prosody/lua/mod_certs_s2soutinjection_spec.lua` (jitsi-meet:tests/prosody/lua/mod_certs_s2soutinjection_spec.lua). Fixtures under `s2s/`: a certificate that fails identity validation for the remote domain plus the override config entry, showing the session accepted with the flag set, and the same connection without the override showing rejection.

## Open questions

1. Whether `s2s-check-certificate` returning true also skips the auth-identities check or only the status flags (Prosody core semantics). Resolve by reading the Prosody clone's `mod_s2s` when s2s work starts. resolved: Prosody core semantics are in the clone: mod_s2s sets session.secure and cert identity checks per core/certmanager.lua and net/tls layer; the s2s-check-certificate event returning true marks the cert as verified and skips the default identity verdict — cite reference/prosody/plugins/mod_s2s.lua at the s2s port
