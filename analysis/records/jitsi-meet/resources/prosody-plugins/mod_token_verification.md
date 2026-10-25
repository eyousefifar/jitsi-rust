---
id: jitsi-meet:resources/prosody-plugins/mod_token_verification.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_token_verification.lua
lang: lua
loc: 201
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: high
requirements: [R-xs-002, R-xs-010]
touchpoints: ["JWT claims room/sub (docs/03 5.1)", "muc-room-pre-create", "muc-occupant-pre-join", "muc#owner IQ"]
rust_crates: [tokio, jsonwebtoken]
perf_items: 1
tests_to_port: ["tests/prosody/mod_token_verification_spec.js"]
fixtures_needed: ["jwt/", "muc/join/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

MUC-side gate that enforces the JWT room claim at join and room-create time. For every join or create it calls `token_util:verify_room()`; admins, allow-listed domains/JIDs, s2s senders, and anonymous users pass through. It also records the verified room on the session and answers `jitsi-verify-session-rooms`, and can block room-config IQs from unauthenticated users (jitsi-meet:resources/prosody-plugins/mod_token_verification.lua:1-12).

## In the system

Built on `token/util.lib.lua`, constructed from the parent VirtualHost context so it sees the same `app_id`/key options as `mod_auth_token` (mod_token_verification.lua:29-48). The resumption flow closes the loop with `mod_auth_token`: on XEP-0198 resume with a changed token, `mod_auth_token` fires `jitsi-verify-session-rooms`, which this module answers (mod_auth_token.lua:209-216 per its record; mod_token_verification.lua:142-173).

## Behavior notes

1. Setup fails closed: the module aborts when it cannot derive the parent host name or context, or when `token_util` is nil (missing `app_id`/key config) (mod_token_verification.lua:29-48).
2. `verify_user` exempts in order: admins, the `token_verification_allowlist` (domain or bare JID), and any session whose connection type is `s2sin` (main participants in visitor mode) (mod_token_verification.lua:71-90).
3. A failed `verify_room` replies with a `cancel/not-allowed` error stanza and, when `verify_room` returned an error tag, appends it as a child in the `http://jitsi.org/jitmeet` namespace (mod_token_verification.lua:93-111).
4. On success it stamps `session.jitsi_meet_verified_room` with the bare room JID for the later resumption re-check (mod_token_verification.lua:114-119).
5. `muc-room-pre-create` and `muc-occupant-pre-join` both run at priority 99 and halt the event (return true) on failure (mod_token_verification.lua:122-140).
6. The `jitsi-verify-session-rooms` handler skips when the session has no verified room or the room no longer exists; a moved-to-breakout session is still checked against its original main room (mod_token_verification.lua:149-163). Failure returns `{res=false, room, error, reason}`, which tells `mod_auth_token` to keep the join-time claims (mod_token_verification.lua:165-172).
7. When `token_verification_require_token_for_moderation` is set, `muc#owner` IQ sets (bare and host routes) from sessions without `auth_token` or `jitsi_meet_room` are rejected with `cancel/not-allowed` ("Room modification disabled for guests"); admins pass. The hook runs at -1, after Prosody's default at -2 (mod_token_verification.lua:54-62, 175-198).
8. `config-reloaded` reloads the two options without a restart (mod_token_verification.lua:58-62, 201).
9. `DEBUG` logging paths call `util.strip_jwt_signature` so tokens never hit logs with signatures (mod_token_verification.lua:66-68, 100-102; util.lib.lua:361-375).

## Rust design

Port as two pieces of the `xmpp` crate: a `RoomClaimGate` middleware in the MUC join/create pipeline (facts 2-5) and a handler for the typed `VerifySessionRooms` event that returns `KeepClaims`/`Reject(room)` (fact 6), consumed by the SASL-resume logic of `mod_auth_token`'s port. Owner-IQ gating (fact 7) becomes a check in the MUC admin-IQ router keyed on `RequireTokenForModeration`. Reuse `token/util.lib.lua`'s ported `verify_room` unchanged; this module owns no crypto. Error tags of fact 3 must serialize as jitmeet-namespace children with the exact upstream names (`room-mismatch`, `room-does-not-exist`, `invalid-regex`, and so on, from the token/util record).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Memoize per-session `verify_room` result keyed by (token hash, room JID) | Join storms with retry loops skip re-verification | medium | Checklist item 5 (docs/10-performance-playbook.md#5): a hammer-bot join retry re-runs room existence lookup and claim matching each time. Cache only successes, invalidate on token change. Gate: count `verify_room` calls per 1000 joins before and after |

## Tests and fixtures

Port `tests/prosody/mod_token_verification_spec.js` (jitsi-meet:tests/prosody/mod_token_verification_spec.js): join allowed/denied by room claim, allowlist exemptions, the error-tag child on rejection, the owner-IQ block for tokenless users. Fixtures under `jwt/` (valid, wrong-room, wildcard sub, regex room claim) and `muc/join/` (the not-allowed error stanza with jitmeet child).

## Open questions

1. Does any deployment rely on the `session.type == 's2sin'` exemption (fact 2) with visitors disabled? Resolve by checking docker-jitsi-meet's visitors.cfg.lua wiring when that repo enters scope. Unverified. blocked: s2sin exemption with visitors disabled — docker-jitsi-meet visitors.cfg.lua wiring check at the xmpp crate gate
