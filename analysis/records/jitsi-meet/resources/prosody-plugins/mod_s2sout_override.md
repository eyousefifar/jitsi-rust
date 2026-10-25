---
id: jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_s2sout_override.lua
lang: lua
loc: 20
kind: source
priority: 1
target: xmpp
subsystem: xmpp.s2sout-override
status: done
decision: port
risk: low
requirements: [R-xs-008]
touchpoints: ["s2sout-pre-connect event", "tcp:// and tls:// override URLs", "XEP-0114 style component ports 5269/5270"]
rust_crates: [tokio, tokio-rustls]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/s2s/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]]]"
---
## Purpose

Redirects outbound s2s connections for chosen domains to a fixed host and port, bypassing SRV discovery. The option `mod_s2sout_override` maps a destination domain to a `tcp://host:port` or `tls://host:port` URL (jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua:1-7).

## In the system

This is the community module with no local logic added; deployments use it to pin s2s toward visitor prosodies or main prosody in containerized setups where DNS names do not resolve (unverified beyond the module header; no in-tree config references it). It pairs with the s2s whitelist, which decides whether the connection may exist at all. The visitor topology of the mod_visitors_component record is the main in-tree s2s consumer.

## Behavior notes

1. The hook runs on `s2sout-pre-connect` and replaces the session's resolver when an override exists for `event.session.to_host` (jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua:9-10).
2. A `tcp://host:port` override resolves a plain TCP connection to that host, port defaulting to 5269 (11-15).
3. A `tls://host:port` override resolves a connection to that host, port defaulting to 5270, keeping the original destination as the TLS server name and the session's existing TLS context (16-18).
4. Any other value leaves the normal resolver in place (implicit; only the two matched shapes act).
1. Structure (citation-gate pass, grep-verified): see `url` (mod_s2sout_override.lua:3).

## Rust design

Port as a dial-plan step in the `xmpp` crate s2s outbound connector (R-xs-008): `fn override_for(to_host: &DomainRef) -> Option<DialTarget>`, where `DialTarget` is `Tcp { host, port: u16 }` or `Tls { host, port, sni: DomainRef }`. The port semantics of facts 2 and 3 stay exact. In our stack the same job belongs to static topology configuration; if s2s lands only for visitors, this becomes one config struct consumed by the connector rather than a hook system.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one map lookup per outbound s2s connection attempt, a rare event against a fixed set of trusted peers.

## Tests and fixtures

No upstream spec exists for this module (unverified; none found under jitsi-meet/tests/prosody), so `tests_to_port` stays empty. Cover it in the `xmpp/s2s/` fixtures: a tcp override dialing the pinned endpoint, a tls override preserving the SNI of the logical domain, and a domain without an override using normal discovery.

## Open questions

1. Which production deployments set `mod_s2sout_override` and for which domains. Resolve from docker-jitsi-meet templates when the visitors port plans s2s. blocked: deployment survey: s2sout_override users (docker-jitsi-meet visitors templates) at the visitors s2s port
