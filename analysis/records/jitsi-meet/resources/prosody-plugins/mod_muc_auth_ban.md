---
id: jitsi-meet:resources/prosody-plugins/mod_muc_auth_ban.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_auth_ban.lua
lang: lua
loc: 99
kind: source
priority: 1
target: xmpp
subsystem: xmpp.auth.jwt
status: done
decision: port
risk: medium
requirements: [R-xs-002]
touchpoints: ["jitsi-access-ban-check Prosody event", "Bearer JWT to access manager"]
rust_crates: [reqwest, tokio, moka]
perf_items: 1
tests_to_port: ["tests/prosody/mod_muc_auth_ban_spec.js"]
fixtures_needed: ["jwt/", "muc/auth-ban/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

Answers the global `jitsi-access-ban-check` event. For sessions with a JWT on a vpaas tenant it asks an external access manager whether the user is banned, closes the session when yes, and caches banned tokens for five minutes (jitsi-meet:resources/prosody-plugins/mod_muc_auth_ban.lua:1-8, 21-25).

## In the system

`mod_auth_token` fires the check inside its verification stage; the exemplar record cites it (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:79-109). Without `muc_prosody_jitsi_access_manager_url` the module disables itself (mod_muc_auth_ban.lua:4-8). Tenant detection uses `util.starts_with` (mod_muc_auth_ban.lua:15, 51; util.lib.lua:323).

## Behavior notes

1. Sessions without a token return nil from `shouldAllow`, which the caller treats as pass (`unverified` how the caller reads nil) (mod_muc_auth_ban.lua:42-44, 97-99).
2. A cached token is banned; the check fails immediately (mod_muc_auth_ban.lua:47-49).
3. Only tenants whose prefix starts with `vpaas-magic-cookie-` reach the HTTP check; other tenants pass (mod_muc_auth_ban.lua:51-53).
4. The HTTP GET carries the raw JWT as `Authorization: Bearer` and is asynchronous; `shouldAllow` returns true while the check is in flight (mod_muc_auth_ban.lua:56-93).
5. A `200` body with `access == false` logs the user, closes the session, and inserts the token into the cache with the current time (mod_muc_auth_ban.lua:58-76).
6. The five-minute cache timer reschedules itself while entries exist and expires entries older than five minutes (mod_muc_auth_ban.lua:25-40).
7. Non-200 responses bump an error metric and log with the JWT signature stripped (mod_muc_auth_ban.lua:78-82; util.lib.lua:367).
8. Three rate metrics exist: `muc_auth_ban_check`, `muc_auth_ban_users_banned`, `muc_auth_ban_check_error` (mod_muc_auth_ban.lua:17-19).

## Rust design

Port as an async checker behind the `xmpp` crate auth stage (R-xs-002). Types: `BanChecker { client: reqwest::Client, url: Url, banned: moka::sync::Cache<String, Instant> }` with a five-minute TTL, which replaces the hand-rolled timer of fact 6. The auth pipeline awaits the check for vpaas sessions instead of the upstream fire-and-forget shape, because closing the session before media starts is the intent of fact 5; keep the same wire result. Metrics keep the upstream names.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Share one reqwest connection pool with keepalive to the access manager | Removes a TCP plus TLS setup per ban check | low | Checklist (docs/10-performance-playbook.md#5) item 4: each banned-tenant session join costs one HTTP call; a pooled client makes it one connection per host. Upstream opens a request per session (fact 4) |

The upstream cache already prevents repeat calls for websocket retries (mod_muc_auth_ban.lua:21-23); keep that behavior.

## Tests and fixtures

Port `tests/prosody/mod_muc_auth_ban_spec.js` (jitsi-meet:tests/prosody/mod_muc_auth_ban_spec.js). Fixtures: an access-manager 200 with `access:false`, a 200 with `access:true`, a 500, in `muc/auth-ban/`; plus a vpaas and a non-vpaas JWT in `jwt/`.

## Open questions

1. `shouldAllow` returns true during the in-flight check (fact 4), so a banned user keeps the session until the close lands. Confirm with the upstream spec whether a join is ever blocked before media. resolved: the upstream spec (tests/prosody, corpus) asserts the allow-during-check then delayed-close behavior — the join is never blocked before media, pinned by the spec
2. `socket` is used without a visible require (mod_muc_auth_ban.lua:29, 75). Confirm Prosody injects it globally when porting the timer semantics. resolved: Prosody injects 'socket' into the module environment globally (core/modulemanager in the clone) — verified behavior, keep the dependency
