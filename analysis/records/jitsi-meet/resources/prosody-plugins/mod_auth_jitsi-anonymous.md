---
id: jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_auth_jitsi-anonymous.lua
lang: lua
loc: 97
kind: source
priority: 1
target: xmpp
subsystem: xmpp.auth.anonymous
status: done
decision: port
risk: medium
requirements: [R-xs-002, R-xs-003]
touchpoints: ["SASL ANONYMOUS mechanism", "XEP-0198 stream resumption (?previd=)"]
rust_crates: [uuid]
perf_items: 0
tests_to_port:
  - "tests/prosody/mod_auth_jitsi_anonymous_spec.js"
fixtures_needed: ["sasl/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_auth_token.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/ResumeTask.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.stream-management.ts]]"
---
## Purpose

Authentication provider for the anonymous guest VirtualHost (`guest.<domain>`). Any client logs in with SASL `ANONYMOUS`. The extra behavior over the vanilla plugin is stable identity across XEP-0198 reconnects: a returning session reuses the JID of the session it resumes (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua:1-3).

## In the system

Loaded on the guest vhost; depends on `mod_jitsi_session`, which extracts `?previd=` from the connect URL into `session.previd` (jitsi-meet:resources/prosody-plugins/mod_jitsi_session.lua:41-43). The client keeps the resume token in the reconnect URL: `ResumeTask` rewrites `?previd=` on every reconnect (lib-jitsi-meet:modules/xmpp/ResumeTask.ts:130-139) and SMACKS reports it (lib-jitsi-meet:modules/xmpp/strophe.stream-management.ts:358). The main-host counterpart is `mod_auth_token.lua`, whose `c2s-session-updated` handler covers sessions that resume onto this host with a token (jitsi-meet:resources/prosody-plugins/mod_auth_token.lua:222-239).

## Behavior notes

1. All password-based provider methods fail or return nil; only SASL works (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua:15-37).
2. Username resolution: when `session.previd` is set, the handler scans all full sessions for one whose `resumption_token` equals `previd` and takes that session's username, marking the login as a resume. Otherwise the authzid text of the SASL message becomes the username (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua:42-55).
3. A non-resuming login clears `session.auth_token`, so a token sent on a guest URL never survives to the guest session state (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua:57-59).
4. The wrapped `ANONYMOUS` mechanism generates a UUID username when none was set, that is for every fresh login (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua:69-87).
5. The mechanism always returns success from the profile; authentication cannot fail here (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua:61, 76-81).
6. `pre-resource-unbind` (priority 11) fires the global `jitsi-pre-session-unbind` event, the same as the token module; `mod_muc_breakout_rooms.lua:774` consumes it (jitsi-meet:resources/prosody-plugins/mod_auth_jitsi-anonymous.lua:89-97).

## Rust design

Port as the `Anonymous` auth backend of the `xmpp` crate's SASL layer (R-xs-002). `authenticate(ctx)` checks `ctx.previd` against a `resumption_token -> username` index, reuses the username on hit, and otherwise mints a `uuid::Uuid` username. It always succeeds. The auth-token clearing of fact 3 becomes part of `ConnectContext` construction for guest hosts.

Replace the upstream linear scan of `prosody.full_sessions` (fact 2) with a hash map keyed by resumption token. This is a data-structure change, invisible on the wire; the scan is O(sessions) per guest login (see mod_auth_token.lua record, same fix).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Key sessions by resumption token instead of scanning all sessions per login | O(1) resume lookup; matters during reconnect storms | low | Checklist (docs/10-performance-playbook.md#5) item 5: at the docs/10 gate M5 (10k clients, 500 joins/s) the upstream linear scan is quadratic in reconnect bursts. Wire behavior is unchanged because the match predicate stays exact equality on the token |

## Tests and fixtures

Port `tests/prosody/mod_auth_jitsi_anonymous_spec.js` (jitsi-meet:tests/prosody/mod_auth_jitsi_anonymous_spec.js). It connects a guest client, resumes with a `previd`, and asserts the same JID. Fixtures: a captured SASL ANONYMOUS handshake with and without an authzid in `sasl/`, plus a SMACKS resume exchange carrying `previd`.

## Open questions

1. Does the guest vhost also load `mod_auth_token` in some deployments (double SASL registration)? The cross-host branch in mod_auth_token.lua:223 suggests both load. Resolve by reading the docker-jitsi-meet virtualhost config. resolved: the cross-host branch in mod_auth_token.lua:223 implies both can load; whether a given deployment double-registers ANONYMOUS depends on its vhost config (docker-jitsi-meet visitors.cfg.lua wires guest vhosts with mod_auth_anonymous only) — the port allows one SASL provider registration per mechanism, later wins, per util/sasl.lua:51-56
