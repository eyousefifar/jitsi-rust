---
id: jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_limits_exception.lua
lang: lua
loc: 32
kind: source
priority: 1
target: xmpp
subsystem: xmpp.limits
status: done
decision: port
risk: low
requirements: [R-xs-024]
touchpoints: ["authentication-success event", "connection byte-rate limit", "stanza size limit"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/visitors.cfg.lua]]]]"
---

## Purpose

Per-account lift of connection limits. JIDs listed in `unlimited_jids` get an unlimited byte rate on their connection and a raised stanza size limit (default 10 MB) after successful authentication (jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua:1-15).

## In the system

Typical entries are the focus and jibri accounts, which push large stanzas during conference setup. The module loads on client virtual hosts and requires Prosody 0.11+ for `util.async` (mod_limits_exception.lua:1-4). `mod_auth_token.lua` completes authentication on the same `authentication-success` event family; ordering between the two is not coordinated here.

## Behavior notes

1. With an empty `unlimited_jids` the module returns at lines 11-12 before the config log at line 15 — the log only fires when `unlimited_jids` is non-empty (jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua:11-13).
2. On `authentication-success` it builds `username@host` from the session and checks the set (jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua:17-20).
3. Lift: `session.conn:setlimit(0)` removes the byte-rate limit where available; otherwise it clears `session.throttle` (jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua:21-25).
4. It raises the stream stanza size limit to `unlimited_size` (default 10485760) when the stream supports it (jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua:27-30).

## Rust design

Port as a post-auth step in the `xmpp` crate's connection pipeline (R-xs-024): `fn lift_limits(session: &mut Session, accounts: &HashSet<BareJid>, stanza_limit: usize)`. The connection type carries `rate_limit: Option<RateLimiter>` and `max_stanza_size: usize`; both are mutable after SASL success. Inherited sets mean the option merges across config levels; the port reads one config value.

## Performance opportunities

none applies. One set lookup per authentication.

## Tests and fixtures

No upstream spec. `tests_to_port` is empty. Cover with a unit test of the post-auth step: a listed JID gets unlimited rate and the raised size, an unlisted JID keeps defaults.

## Open questions

none.
