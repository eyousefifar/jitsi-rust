---
id: docker-jitsi-meet:prosody/rootfs/prosody-plugins/sasl_cyrus.lua
repo: docker-jitsi-meet
path: prosody/rootfs/prosody-plugins/sasl_cyrus.lua
lang: lua
loc: 169
kind: source
priority: 2
target: shared
subsystem: xmpp.auth.ldap
status: done
decision: replace
risk: low
requirements: [R-xs-002]
touchpoints: ["SASL mechanisms (server-side exchange)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua]]"
---
## Purpose

Lua wrapper object around the `lua-cyrussasl` C binding. It builds the SASL server state machine (mechanism list, first step, subsequent steps) that `mod_auth_cyrus.lua` hands to Prosody. It is a plain Lua library, not a Prosody module (docker-jitsi-meet:prosody/rootfs/prosody-plugins/sasl_cyrus.lua:167-169).

## In the system

Only `mod_auth_cyrus.lua` requires it (`module:require "sasl_cyrus".new`, mod_auth_cyrus.lua:22) and calls `new(realm, service_name, app_name, host_fqdn)` per realm. Prosody's core `saslauth` drives the object through `mechanisms()`, `select()`, and `process()` (sasl_cyrus.lua:123-165).

## Behavior notes

1. `init` runs `cyrussasl.server_init` once per process inside pcall; failure logs an error and leaves the library uninitialized (docker-jitsi-meet:prosody/rootfs/prosody-plugins/sasl_cyrus.lua:70-79).
2. `new` calls `cyrussasl.server_new(service_name, host_fqdn, realm, ...)` and returns nil on failure (86-94); host_fqdn nil means gethostname, which matters for GSSAPI service tickets (82-85).
3. A canonicalization callback strips everything after `@` from the authenticated username, so the XMPP node is the bare user (98-105).
4. Security layers are disabled: `cyrussasl.setssf(cyrus, 0, 0xffffffff)` (107), so integrity/privacy layers are never negotiated over SASL (TLS carries protection).
5. The mechanism table comes from `cyrussasl.listmech` split on spaces (108-113).
6. `process` maps the C result code to Prosody outcomes (140-164): SASL_OK -> `success` (after the optional provisioning check returns `not-authorized` when the user is unknown to Prosody, 150-152); SASL_CONTINUE -> `challenge`; -4 -> `invalid-mechanism`; -13 -> `not-authorized`; anything else -> `undefined-condition` with the text from the error table (22-61).
7. The authenticated username is refreshed after every step from `cyrussasl.get_username` (147).
8. `clean_clone` returns a fresh object with the same realm and service name (118-120).

## Rust design

`decision: replace`: drop the C bridge entirely. The Rust SASL layer (R-xs-002) implements each mechanism natively, so this file's role reduces to two behaviors the port must keep: the error-code-to-XMPP-condition mapping (fact 6) and the username canonicalization rule (fact 3). The provisioning callback (mod_auth_cyrus.lua:74-82) becomes a post-verification hook on the backend trait. No security-layer negotiation is implemented, matching fact 4, since TLS is mandatory on all client transports in this deployment.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Runs once per connection during SASL; docs/10 section 5 hot-path items do not apply |

## Tests and fixtures

No upstream tests in this repo. The SASL condition mapping (fact 6) is the test surface: a fixture table of SASL result codes to expected `<failure>` conditions, exercised through the xmpp crate's SASL handler tests alongside the `sasl/` fixture planned in the jitsi-meet.cfg.lua record.

## Open questions

1. Which mechanisms a real LDAP-backed deployment advertises (depends on the Cyrus config, not this file); resolve only if an LDAP backend is actually built. resolved: deferred by design: mechanisms depend on the Cyrus/LDAP deploy-time config (env.example:172-232); only relevant if the LDAP backend is actually built — the port advertises what the SASL backend negotiates
