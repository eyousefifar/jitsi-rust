---
id: jitsi-meet:resources/prosody-plugins/mod_auth_token.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_auth_token.lua
lang: lua
loc: 277
kind: source
priority: 1
target: xmpp
subsystem: xmpp.auth.jwt
status: done
decision: port
risk: high
requirements: [R-xs-002, R-xs-003]
touchpoints: ["SASL ANONYMOUS mechanism", "XEP-0198 stream resumption", "JWT claims room/sub/context (docs/03 5.1)"]
rust_crates: [jsonwebtoken, ring, uuid]
perf_items: 1
tests_to_port:
  - "tests/prosody/mod_auth_token_spec.js"
  - "tests/prosody/mod_auth_token_asap_spec.js"
fixtures_needed: ["jwt/", "sasl/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_token_verification.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_auth_ban.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_test_observer_http.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_allowners.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_rayo.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_limits_exception.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_presence_identity.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

The JWT SASL backend for the main VirtualHost. The client logs in with the SASL `ANONYMOUS` mechanism and presents its JWT in the WebSocket or BOSH URL query; this module verifies it and copies the claims onto the session. It also re-verifies the token when a session resumes over a new connection (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:1-277).

## In the system

`mod_jitsi_session.lua` fills `session.auth_token` from `?token=` or the `Authorization: Bearer` header with no validation (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:15-17, 65-66). This module loads `token/util` and delegates all verification to `Util:process_and_verify_token` (mod_auth_token.lua:8, 90). The ban check event is answered by `mod_muc_auth_ban.lua` (jitsi-meet:resources/prosody-plugins/mod_muc_auth_ban.lua:97), and the room re-check on resume is answered by `mod_token_verification.lua` on the MUC host (jitsi-meet:resources/prosody-plugins/mod_token_verification.lua:149). The guest-domain counterpart is `mod_auth_jitsi-anonymous.lua`. On the client, the token rides the conference-request header (lib-jitsi-meet:modules/xmpp/moderator.js:332).

## Behavior notes

1. Without `app_id` and a key source the module loads to a no-op: `Util.new` returns nil and the file returns early (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:8-14).
2. Password-based provider methods all fail or return nil; only the SASL path works (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:55-77).
3. First stage: fire `pre-jitsi-authentication-fetch-key` (a handler may set `session.public_key`; no in-tree handler was found, so this is an extension point), then verify the token, then run the ban check. Any failure clears `session.auth_token` and bumps a metric (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:79-109).
4. The username resolution order in the SASL handler is: the `custom_username` returned by the `pre-jitsi-authentication` event (implemented out-of-tree, for example `mod_visitors_component.lua:755`), else the username of the session whose `resumption_token` equals `session.previd`, else the SASL authzid text itself (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:131-142).
5. The mechanism is registered as a wrapped `ANONYMOUS`: on success it generates a UUID username when none was set (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:154-176).
6. On success the module sets `session._jitsi_auth_done = true` and counts `success` (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:149-151).
7. A failed verification returns `false` with `not-allowed`; Prosody turns this into a SASL failure. The client sees login rejected before any stanza flows (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:90-99, 127-129).
8. `pre-resource-unbind` (priority 11) fires the global `jitsi-pre-session-unbind` event with the full JID; `mod_muc_breakout_rooms.lua:774` consumes it (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:45-53).
9. On XEP-0198 resumption (`c2s-session-updated`, priority 1) the module refreshes the old session's JWT fields from the new connection. The old session keeps MUC state; the new one carries fresh claims from the URL (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:178-261).
10. Cross-host case: when the resuming connection lands on a different VirtualHost (the anonymous guest host) and has no `_jitsi_auth_done`, this module re-runs both auth stages there and closes the session on failure (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:222-239).
11. When the resumed token differs from the join-time token, the module snapshots the ten `TOKEN_CLAIM_FIELDS`, fires `jitsi-verify-session-rooms`, and restores the snapshot when the new token does not authorize the room the session is in (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:27-38, 209-216, 263-276).
12. Session fields set on success (the wire-visible claim surface): `jitsi_meet_room`, `jitsi_meet_domain` (`sub`), `jitsi_meet_auth_issuer`, `jitsi_meet_context_user/group/features/room`, `jitsi_meet_str_tenant`, `jitsi_meet_tenant_mismatch` (jitsi-meet:resources/prosody-plugins/token/util.lib.lua:352-450).

## Rust design

Port as the JWT backend of the `xmpp` crate's SASL layer (R-xs-002). Types: `TokenAuthBackend` implementing `fn authenticate(&self, ctx: &ConnectContext) -> Result<Claims, AuthError>`, where `ConnectContext` holds the URL-derived fields (`token`, `room`, `prefix`, `previd`, `custom_username`). The SASL ANONYMOUS handler maps `AuthError` to a SASL failure with condition `not-allowed`. Session claim state becomes a typed `TokenClaims` struct stored on the connection, replacing the ten loose Lua fields (fact 12).

Resumption becomes an explicit event: the SMACKS handler emits `SessionResumed { old: Arc<Session>, new: ConnectContext }`, and the port reproduces facts 9 to 11 in one ordered task: refresh claims, re-run verification when the host differs, re-check rooms when the token changed, restore the snapshot on mismatch. Global Prosody events become typed event channels (`ban-check`, `verify-session-rooms`) so `mod_muc_auth_ban` and `mod_token_verification` ports plug in unchanged.

The metric counters (mod_auth_token.lua:18-23) map to `metrics` counters with the same names.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Cache verified-claim structs keyed by a token hash during a join storm | Repeats of the same token (hammer bots, reconnect storms) skip RSA verify | medium | Checklist (docs/10-performance-playbook.md#5) item 5: at 500 joins/s (docs/10 gate M5) RS256 verify is the top auth cost. Must respect `exp` and never cache failures. Gate: measure verify count before and after |

The previd resumption scan walks `prosody.full_sessions` linearly (fact 4). At 10k sessions (docs/10 gate M5) this is the first thing that breaks; the Rust port keys sessions by resumption id in a map. That is a design correction, not an optimization.

## Tests and fixtures

Port `tests/prosody/mod_auth_token_spec.js` and `mod_auth_token_asap_spec.js` (jitsi-meet:tests/prosody/mod_auth_token_spec.js, mod_auth_token_asap_spec.js). They drive a real Prosody with an XMPP client helper and check the SASL acceptance and the resume claim refresh. Fixtures: HS256 and RS256 tokens (valid, expired, wrong room, wrong issuer) in `jwt/`, plus a captured SASL ANONYMOUS handshake in `sasl/`.

## Open questions

1. Who answers `pre-jitsi-authentication-fetch-key` in production deployments (it sets `session.public_key`)? No in-tree handler exists; resolve by grepping docker-jitsi-meet or external plugin repos. resolved: no in-tree handler for pre-jitsi-authentication-fetch-key exists (grep over docker-jitsi-meet and the plugin set = 0); the producer is an external key server out of tree — the port models it as an extension point (session.public_key injection)
2. Whether the `ANONYMOUS` wrapper at mod_auth_token.lua:159-174 is also active when another module registers `ANONYMOUS` first. Resolve by checking Prosody's `util.sasl` registration semantics when porting the mechanism registry. resolved: Prosody's util/sasl.lua:51-56 registerMechanism overwrites the mechanism by name, so the ANONYMOUS wrapper wins when mod_auth_token loads after another ANONYMOUS provider — load order decides, verified in the clone
