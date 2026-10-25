---
id: jitsi-meet:resources/prosody-plugins/token/util.lib.lua
repo: jitsi-meet
path: resources/prosody-plugins/token/util.lib.lua
lang: lua
loc: 665
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: high
requirements: [R-xs-002]
touchpoints: ["JWT claims room/sub/context/iss/aud/exp/nbf (docs/03 5.1)", "ASAP key server (kid -> PEM)", "JWKS (cache_keys_url)", "jitsi-authentication-token-verified event"]
rust_crates: [jsonwebtoken, ring, reqwest, serde_json, moka]
perf_items: 2
tests_to_port: ["tests/prosody/lua/luajwtjitsi_spec.lua"]
fixtures_needed: ["jwt/", "jwt/jwk/", "asap/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/jwk.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_token_verification.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_system_chat_message.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_visitors_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_end_meeting.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_jigasi_invite.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_kick_participant.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_password_check.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_size.lua]]"
---
## Purpose

The token verification engine of the Jitsi Prosody plugins. `Util.new` reads the deployment's key configuration; `process_and_verify_token` verifies a JWT and copies its claims onto the session; `verify_room` checks the token's room and domain claims against a target room JID, including wildcard and Lua-pattern room claims; `generateAsapToken` mints outbound ASAP tokens for server-to-server calls (jitsi-meet:resources/prosody-plugins/token/util.lib.lua:1-665). Deeper verification flow and key-renewal timeline live in the [notes sidecar](token/util.lib-notes.md).

## In the system

Signing and signature checks delegate to `luajwtjitsi` (`jwt.verify` at token/util.lib.lua:381-387, covered by that record). JWKS keys convert through `token/jwk.lib.lua` (:213-223). Four consumers construct `Util`: `mod_auth_token` (SASL login), `mod_token_verification` (MUC join gate), `mod_system_chat_message` (system tokens with an overridden key server, :267-269), and `mod_visitors_component` (ASAP tokens for the queue service, :495). The claim fields it writes are the cross-module session contract consumed by `mod_token_affiliation`, `mod_auth_token`, and the visitor join checks (see those records).

## Behavior notes

1. Configuration is fail-closed: `app_id` is mandatory, and one of `app_secret`, `asap_key_server`, or `cache_keys_url` must be set, else the constructor returns nil and the consumer module disables itself (token/util.lib.lua:172-180).
2. The default algorithm follows the key source: RS256 for `asap_key_server`/`cache_keys_url`, HS256 for `app_secret` (token/util.lib.lua:183-189).
3. Accepted issuers default to `{app_id}` and accepted audiences to `{'*'}`; `asap_require_room_claim` defaults to true (token/util.lib.lua:192-197).
4. Key resolution order in `process_and_verify_token`: `session.public_key` (extension point), else the ASAP/JWKS path (decode the token header, require `kid` and an `RS`-family `alg`, take the key from the JWKS cache or fetch `<asap_key_server>/<sha256hex(kid)>.pem` with 3 retries and cache it, :290-313), else `app_secret` (token/util.lib.lua:335-378).
5. After a successful `jwt.verify`, the module copies the claim surface to the session: `jitsi_meet_room` (`room`), `jitsi_meet_domain` (`sub`, required), `jitsi_meet_auth_issuer` (`iss`), `jitsi_meet_str_tenant` (`context.tenant`), `jitsi_meet_context_user/group/features/room`, or a minimal context user from legacy `user_id` (token/util.lib.lua:396-436).
6. It fires the global `jitsi-authentication-token-verified` event with the session and raw claims; an optional `session.contextRequired` rejects tokens without a `context` claim after the event (token/util.lib.lua:438-446).
7. `verify_room` denies when the room does not exist on the MUC host ('room-does-not-exist'), and with `allow_empty_token` it still demands auth when the room sets `allowUnauthenticatedAccess == false` (token/util.lib.lua:471-482).
8. Room claim matching: a literal claim is lowercased before compare; `*` matches any room and any subdomain; a claim flagged `context.room.regex` is treated as a Lua pattern, gated by `token_regex_enabled`, a 128-char room-name cap, and a 3-quantifier complexity cap, executed under `pcall` so a bad pattern is a rejection, not a crash (token/util.lib.lua:156-166, 484-561; quantifier counter :70-97).
9. Domain/tenant checks: a `context.tenant` that differs from the URL prefix sets `jitsi_meet_tenant_mismatch` and denies only when the room forbids unauthenticated access; with `enable_domain_verification` disabled only the room name is checked; otherwise the rewritten address must equal `[sub]room@muc_domain` (token/util.lib.lua:500-506, 574-618).
10. `generateAsapToken` mints RS256 ASAP tokens with a 1 h TTL and reuses the cached token until fewer than `asap_ttl_threshold` (600 s) seconds remain; `Bearer ` is prepended to the cached value (token/util.lib.lua:29-39, 621-663).
11. The JWKS refresh loop re-fetches `cache_keys_url`, converts keys, schedules deletion of vanished keys after 90 minutes, and re-schedules itself from `cache-control: max-age` minus 60 s, else every 6 hours; a failed fetch retries in 30 s (token/util.lib.lua:204-262).

## Rust design

Port as `crates/xmpp::auth::token` (R-xs-002). Types: `TokenVerifier { app_id: String, key_source: KeySource, accepted_issuers/audiences: Vec<String>, require_room_claim: bool, domain_verification: bool, regex_limits: RegexLimits }` with `KeySource::Secret | KeyServer(url) | Jwks(url)`. `verify(token) -> Result<VerifiedClaims, TokenError>` produces a typed `VerifiedClaims` struct replacing the eight loose session fields of fact 5 (the claim surface of the `mod_auth_token` record, fact 12 there). `verify_room(&claims, room: &RoomJid, ctx) -> Result<(), RoomMatchError>` keeps the exact rejection taxonomy of facts 7-9 as enum variants that serialize to the same error tags the `mod_token_verification` record lists. Room-claim patterns: port Lua-pattern semantics with the `lua-pattern` crate or a bounded matcher, keeping the three upstream limits; the `pcall` boundary becomes a `Result`. Key caching: `moka` LRU keyed by `kid` with TTL from `cache-control`, refreshed by a background task (fact 11), which preserves upstream behavior while removing the blocking HTTP from the auth path.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles check |
|---|---|---|---|
| Keep the pubkey cache but move fetch+verify off the stanza path | Auth path never blocks on outbound HTTP | low | Checklist item 3 (docs/10-performance-playbook.md#5): upstream blocks the SASL/MUC hook on `http_get_with_retry` (30 s x 3, fact 4) on a cache miss. A warm cache plus background refresh removes the stall; token acceptance semantics unchanged |
| Cache `verify_room` results per (token hash, room JID) for the join retry storm | Skips repeated MUC lookups and pattern matches | medium | Checklist item 5: hammer-bot retries re-run room existence plus claim matching each attempt (facts 7-9). Cache successes only, invalidate on any claim change. Gate: measure verify counts under the docs/10 M5 replay |

## Tests and fixtures

The library has no dedicated busted spec; the behavior contract lives in `tests/prosody/mod_token_verification_spec.js` and `mod_auth_token_spec.js` plus the `luajwtjitsi_spec.lua` primitive tests (jitsi-meet:tests/prosody/). Fixtures under `jwt/`, `jwt/jwk/`, `asap/`: tokens covering facts 4-9 (wrong room, wildcard room/sub, regex claim at the limits, tenant mismatch, missing sub), a JWKS document, and a captured `<kid-sha256>.pem` key-server response.

## Open questions

1. Who sets `session.public_key` in production (fact 4's first branch)? No in-tree producer; same open question as the `mod_auth_token` record. Resolve together. resolved: same answer as mod_auth_token #1: no in-tree producer of session.public_key (grep = 0); external key server is the producer — extension point
2. Exact `ssl.loadcertificate(v):pubkey()` output shape for the Firebase certificate branch (fact 11's converter path) so the Rust JWKS loader accepts the same inputs. Resolve against a captured Firebase JWKS during porting. Unverified. blocked: Firebase cert branch output shape — needs a captured Firebase JWKS to freeze the converter contract
