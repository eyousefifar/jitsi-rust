---
id: jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_s2s_whitelist.lua
lang: lua
loc: 26
kind: source
priority: 1
target: xmpp
subsystem: xmpp.s2s-whitelist
status: done
decision: port
risk: medium
requirements: [R-xs-008]
touchpoints: ["route/remote routing event", "s2s-stream-features event", "XMPP error cancel/not-allowed", "stream error policy-violation"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: ["xmpp/s2s/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_s2sout_override.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/prosody.cfg.lua]]]]"
---

## Purpose

Federation gate: XMPP server-to-server traffic is allowed only to and from domains on the `s2s_whitelist` option. Everything else is refused, which turns open federation into a closed deployment topology (jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua:1-4).

## In the system

`mod_rate_limit.lua:199-208` relies on this module: s2s sessions skip per-session throttling because the whitelist already restricts them to trusted peers. The visitors topology (the mod_visitors records) rides s2s between the main prosody and visitor nodes, so deployment whitelists must contain the visitor domains. Outbound destinations can be pinned with the companion override in the mod_s2sout_override record.

## Behavior notes

1. The `route/remote` hook at priority 100 checks every outbound stanza's destination host. A non-whitelisted destination gets an error reply `cancel/not-allowed` with text "Communication with this domain is restricted", and the stanza stops (jitsi-meet:resources/prosody-plugins/mod_s2s_whitelist.lua:6-17).
2. Error stanzas are dropped silently toward non-whitelisted domains, so the gate never generates error loops (8-12).
3. The `s2s-stream-features` hook at priority 1000 closes an inbound s2s connection from a non-whitelisted host with the stream error `policy-violation` and the same text (19-26).
4. The option is an inherited set, so VirtualHost-level config can extend a global list (4).

## Rust design

Port as two checks in the `xmpp` crate s2s layer (R-xs-008): one outbound route guard returning `Restricted` before dialing or queuing, and one inbound handshake guard that closes the stream with `policy-violation`. Config: `s2s_whitelist: HashSet<DomainRef>` with the inherited-set semantics of fact 4. Since our port starts without s2s (R-xs-008), this module defines the shape for the day visitors need it: a closed allow-list, never an open federation default.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one set lookup per outbound s2s stanza and one per inbound s2s handshake; s2s traffic is restricted to a handful of trusted visitor nodes by design.

## Tests and fixtures

No upstream spec exists for this module (unverified; none found under jitsi-meet/tests/prosody), so `tests_to_port` stays empty. Fixtures under `xmpp/s2s/`: an outbound stanza to a non-whitelisted domain with its `not-allowed` reply, an inbound handshake from a non-whitelisted host closing with `policy-violation`, and an error-stanza drop.

## Open questions

none.
