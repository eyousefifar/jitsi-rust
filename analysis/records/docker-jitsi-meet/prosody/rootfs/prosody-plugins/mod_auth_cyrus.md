---
id: docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua
repo: docker-jitsi-meet
path: prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua
lang: lua
loc: 85
kind: source
priority: 2
target: shared
subsystem: xmpp.auth.ldap
status: done
decision: replace
risk: low
requirements: [R-xs-002]
touchpoints: ["SASL mechanisms (GSSAPI/PLAIN via Cyrus)"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[docker-jitsi-meet:prosody/rootfs/prosody-plugins/sasl_cyrus.lua]]"
  - "[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]"
---
## Purpose

Prosody auth provider that delegates the whole SASL exchange to the system Cyrus SASL library (libsasl2), typically backed by LDAP or Kerberos in Jitsi deployments. It is a vendored copy of the upstream Prosody module (docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua:1-85).

## In the system

Loaded on the main vhost only when `PROSODY_AUTH_TYPE=ldap`: the config sets `authentication = "cyrus"` with `cyrus_application_name = "xmpp"` and enables the module (docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua:141-144, 199-201). It pulls its SASL machinery from the sibling library `sasl_cyrus.lua` (mod_auth_cyrus.lua:22).

## Behavior notes

1. Options read at load: `cyrus_service_realm`, `cyrus_service_name` (default `xmpp`), `cyrus_application_name` (default `prosody`), `cyrus_require_provisioning`, `cyrus_server_fqdn` (docker-jitsi-meet:prosody/rootfs/prosody-plugins/mod_auth_cyrus.lua:14-18).
2. The SASL factory binds realm, service name, application name, and optional host FQDN (mod_auth_cyrus.lua:24-31); it temporarily unlocks the Prosody global sandbox to require the helper (20-23).
3. Startup diagnostic logs the available mechanism list, or an error when the Cyrus library offers none (33-43).
4. All password-provider methods fail: `test_password`, `get_password`, `set_password`, and `create_user` return errors; authentication is SASL-only (51-72).
5. `user_exists` returns true unconditionally unless `cyrus_require_provisioning` is set, in which case it defers to the internal user manager (63-68).
6. `get_sasl_handler` returns the Cyrus SASL object and, with provisioning required, attaches a `require_provisioning` callback checked after successful authentication (74-82).
7. Registration is via `module:provides("auth", provider)` under provider name `cyrus` (84).

## Rust design

`decision: replace`: the Rust `xmpp` crate will not link libsasl2. The port keeps the R-xs-002 auth-provider trait (`test_password`, `user_exists`, `sasl_handler`) and implements an optional async LDAP backend (for example via the `ldap3`-style crate) behind it, replacing the Cyrus GSSAPI/PLAIN bridge. What must be preserved is the wire surface: the mechanism list advertised in stream features, the SASL challenge/failure conditions produced by `sasl_cyrus.lua`, and the provisioning gate (facts 4-6) which maps to a post-auth allow-list check. Kerberos/GSSAPI is out of scope unless a deployment needs it; it stays an open backend slot in the trait.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Auth path runs once per connection, not per message (docs/10 section 5 items 1-4 do not apply); the replace decision removes a C-library FFI hop per SASL step, which is a design simplification, not a measured optimization |

## Tests and fixtures

None in the worklist and no upstream test files ship in this repo. If the LDAP backend is built, add an integration fixture with a containerized LDAP directory and a captured SASL PLAIN handshake; otherwise the record's acceptance is the trait slot compiling with the other backends.

## Open questions

1. Whether any docker-compose profile in this repo actually ships LDAP configuration (env vars for the Cyrus options); resolve by grepping `docker-compose.yml` and `env.example` for `AUTH_TYPE=ldap`. resolved: the docker LDAP profile exists: reference/docker-jitsi-meet/env.example:172 selects AUTH_TYPE internal|jwt|ldap|matrix and :194-232 document the LDAP_* env vars that feed the Cyrus options
