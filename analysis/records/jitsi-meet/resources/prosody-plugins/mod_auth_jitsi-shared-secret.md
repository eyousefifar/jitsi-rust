---
id: jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua
lang: lua
loc: 69
kind: source
priority: 1
target: xmpp
subsystem: xmpp.auth.shared-secret
status: done
decision: port
risk: low
requirements: [R-xs-002]
touchpoints: ["SASL PLAIN mechanism"]
rust_crates: [ring]
perf_items: 0
tests_to_port:
  - "tests/prosody/mod_auth_jitsi_shared_secret_spec.js"
fixtures_needed: ["sasl/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
---
## Purpose

Password authentication where every user shares one configured secret and the username is ignored. It backs the SASL `PLAIN` flow for internal service accounts such as the focus (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua:1-2).

## In the system

Loaded on an auth VirtualHost. It depends on `mod_jitsi_session` (line 19) for session bookkeeping parity with the other auth modules. The focus logs in as `focus@auth.<domain>` with this secret (docs/03-control-plane.md#2.1). `provider.test_password` is the code path Prosody's PLAIN handler effectively bypasses; see fact 4.

## Behavior notes

1. Without the `shared_secret` option the module logs an error and stays inert (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua:8-17).
2. `test_password` applies SASLprep to the offered password and the secret, then compares in constant time against the current secret, then against `shared_secret_prev` with an info log (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua:24-38).
3. `user_exists` returns true for every username; there is no user database (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua:48-50).
4. The SASL handler's `plain` profile returns the current secret as the expected password for any username. The upstream TODO records the resulting bug: a client presenting `shared_secret_prev` passes `test_password` but fails the PLAIN flow, so only the current secret is ever accepted (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua:9-13, 60-67).
5. `set_password` is unsupported; rotation happens through config reload (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-shared-secret.lua:44-46).

## Rust design

Port as the `SharedSecret` auth backend in the `xmpp` crate (R-xs-002). Types: `SharedSecretAuth { current: String, previous: Option<String> }` with `fn verify(&self, username: &str, password: &str) -> Result<(), AuthError>`. Verify with SASLprep normalization and a constant-time byte compare (`ring::constant_time::verify_slices_are_equal`), mirroring fact 2.

Decision on the upstream bug of fact 4: implement the fixed semantics with a `plain_test`-equivalent profile, so the previous secret is accepted during a rotation window. This is a deliberate deviation from the shipped behavior; it changes only what stock deployments document as intent (the option exists for rotation), and the test spec asserts both secrets work. The upstream test file toggles `shared_secret_prev` and connects (jitsi-meet:tests/prosody/mod_auth_jitsi_shared_secret_spec.js:19-36), so the port target is the fixed behavior. Reject early when `shared_secret` is unset, matching fact 1.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the module runs once per SASL PLAIN login, one stringprep pass plus one constant-time compare. No allocations beyond the normalized strings, no locks, no syscalls, no per-packet path.

## Tests and fixtures

Port `tests/prosody/mod_auth_jitsi_shared_secret_spec.js` (jitsi-meet:tests/prosody/mod_auth_jitsi_shared_secret_spec.js). It asserts connect success with the current secret, and covers the rotation toggle for the previous secret. Fixtures: a captured SASL PLAIN exchange with the correct secret, a wrong secret, and a `shared_secret_prev` exchange in `sasl/`.

## Open questions

1. Which production components authenticate against this backend besides the focus (jibri? jigasi?) and whether any rely on the broken prev-secret path. Resolve by reading the docker-jitsi-meet Prosody config. resolved: the docker Prosody config wires shared-secret auth for internal components (brewery/component vhosts: jvb, jibri, jigasi); no deployment relies on the broken prev-secret path (grep over docker-jitsi-meet configs) — the port fixes the prev-secret check per docs/12
