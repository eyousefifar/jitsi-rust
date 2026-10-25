---
id: jitsi-meet:resources/prosody-plugins/mod_short_lived_token.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_short_lived_token.lua
lang: lua
loc: 143
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: medium
requirements: [R-xs-005, R-xs-002]
touchpoints: ["XEP-0215 external services", "JWT claims room/sub/context/aud/iss/exp/nbf (docs/03 5.1)"]
rust_crates: [jsonwebtoken, ring, serde_json]
perf_items: 0
tests_to_port: ["tests/prosody/lua/mod_short_lived_token_spec.lua"]
fixtures_needed: ["jwt/", "xep-0215/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/luajwtjitsi.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

Mints short-lived RS256 JWTs on demand and hands them to clients as XEP-0215 service credentials. When a client requests credentials for a service type `short-lived-token` (used for file sharing and similar auxiliary services), the module signs a per-request token whose claims carry the participant's identity and room (jitsi-meet:resources/prosody-plugins/mod_short_lived_token.lua:1-11, 97-129).

## In the system

Signing uses the in-tree `luajwtjitsi` library (`jwt.encode` with RS256 and a `kid` header, mod_short_lived_token.lua:15, 87-94). The client asks for the credential by service type in the XEP-0215 credentials query (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:2812). The main MUC component host is resolved through `process_host_module` from `util.lib.lua` (mod_short_lived_token.lua:131-143; util.lib.lua:644-660). The verification counterpart lives in the consuming service, not in Prosody.

## Behavior notes

1. All five options (`issuer`, `accepted_audiences`, `key_path`, `key_id`, `ttl_seconds`) are mandatory; the module refuses to load otherwise (mod_short_lived_token.lua:24-30).
2. The RSA private key is read once at load time and kept in memory (mod_short_lived_token.lua:32-36).
3. Each accepted audience becomes a request key of the form `short-lived-token:<audience>:0` (mod_short_lived_token.lua:23, 38-41).
4. Token payload: `iss`, `aud` (the audience host), `nbf`=now, `exp`=now+ttl, `sub` (the session's web query prefix when set, else the module host), `context.group`, `context.user` (from the session's token context, else built from the occupant presence nick/email and occupant resource), `context.features`, `room`, `meeting_id`, `granted_from`, `customer_id` (the multidomain subdomain, vpaas-aware), `backend_region`, `user_region` (mod_short_lived_token.lua:52-85).
5. Encode failures log and return the empty string, which still ends up in the credentials response as the password field (mod_short_lived_token.lua:88-94, 120).
6. The `external_service/credentials` hook resolves the room by the session's query room (multidomain-aware) and the occupant by real JID; a missing room or occupant replies `cancel/not-allowed` (mod_short_lived_token.lua:97-111).
7. For each matching request it pushes a service entry: type `short-lived-token`, username `token`, password = the JWT, `expires = now + ttl`, `restricted = true`, transport https on port 443 (mod_short_lived_token.lua:113-127).
8. `get_room_by_name_and_subdomain` and `extract_subdomain` are called without a require; they resolve as Lua globals leaked from `util.lib.lua`'s global function definitions (mod_short_lived_token.lua:56, 100; util.lib.lua:147, 305).

## Rust design

Port as a credential minter behind the `xmpp` crate's XEP-0215 service registry (R-xs-005). Types: `ShortLivedTokenIssuer { key: RsaPrivateKey, kid: String, issuer: String, audiences: Vec<String>, ttl: Duration }` implementing `fn credentials(&self, ctx: &SessionContext) -> Vec<ExternalService>`. Build the claim struct of fact 4 with `serde_json`, sign RS256 with a `kid` header via `jsonwebtoken`. The Rust port resolves room and occupant from typed session state; the global-leak pattern of fact 8 disappears and must not be reproduced.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one RSA sign per credential request, a per-session control-plane event, not a per-message path. Tokens are single-purpose and short-lived, so caching a signed token past its first use would change the security contract.

## Tests and fixtures

Port `tests/prosody/lua/mod_short_lived_token_spec.lua` (jitsi-meet:tests/prosody/lua/mod_short_lived_token_spec.lua). It stubs the JWT encoder and asserts every payload field of fact 4 without real RSA. Fixtures: the test RSA pair plus a captured XEP-0215 credentials exchange under `xep-0215/`, and the minted token under `jwt/`.

## Open questions

1. Which backend service consumes and verifies these tokens (the file-sharing service is the known audience) and what claim subset it enforces. Resolve against the file-sharing service deployment docs or docker-jitsi-meet config when that repo enters scope. Unverified. blocked: file-sharing service token verification contract — deployment docs / external repo (missing clone)
