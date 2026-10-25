---
id: jitsi-meet:resources/prosody-plugins/mod_muc_password_check.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_password_check.lua
lang: lua
loc: 236
kind: source
priority: 1
target: xmpp
subsystem: xmpp.http.room-password
status: done
decision: port
risk: medium
requirements: [R-xs-002, R-xs-010]
touchpoints: ["HTTP GET/PUT /room-info", "ASAP Bearer token (RS256)", "JSON {conference, passcodeProtected, lobbyEnabled}", "JSON {valid}"]
rust_crates: [tokio, axum, serde_json, jsonwebtoken]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_password_check_spec.js"]
fixtures_needed: ["http/room-info/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
---
## Purpose

HTTP endpoint pair at `/room-info` for the Jigasi dial-in IVR. GET reports whether a room is passcode protected and whether a lobby is attached. PUT validates a caller-entered passcode against the room password. The dialplan runs outside the shard, so nginx routes the request to the shard hosting the room (jitsi-meet:resources/prosody-plugins/mod_muc_password_check.lua:1-7, 22-51).

## In the system

The routes register on the `muc_mapper_domain_base` host, where Prosody's HTTP server listens on port 5280 (jitsi-meet:resources/prosody-plugins/mod_muc_password_check.lua:48-51, 226-236). Token verification reuses `token/util.lib.lua` (`Util.new` plus `process_and_verify_token`), the same verifier as the SASL path in the mod_auth_token record (63, 98). The consumer is the external Jigasi dialplan through the `/_api/room-info` nginx location; no in-tree caller exists (2-7, unverified beyond the header). `room._data.lobbyroom` is set by `mod_muc_lobby_rooms.lua:279`. The room password itself comes from the MUC join `<x><password>` path that `mod_muc_password_whitelist.lua:53` also injects.

## Behavior notes

1. Without `muc_mapper_domain_base` the module logs a warning and disables itself (jitsi-meet:resources/prosody-plugins/mod_muc_password_check.lua:69-73). Routes `GET room-info` and `PUT room-info` run inside `async_handler_wrapper` (229-235).
2. `enable_password_token_verification` defaults to true. When true, a missing `Authorization` header fails with 403; when false, any request passes, so the endpoint must not be publicly reachable (18-20, 65-67, 82-94).
3. Verification delegates to `token_util:process_and_verify_token` with a synthetic session holding `auth_token`; failure returns 403 (96-105, 139-141).
4. The intended deployment puts the module on a dedicated VirtualHost (`jigasi.meet.jitsi`) with its own `asap_key_server`, `asap_accepted_issuers`, and `asap_accepted_audiences`, so main-host login tokens fail. A valid token authorizes every room; no room claim is checked (9-16).
5. Room addressing: `room` and `prefix` query params are form-decoded and url-encoded, then joined as `room@[prefix.]base`; a non-empty prefix wraps the node as `[sub]room` for multidomain (117-130).
6. GET returns `{conference: room.jid, passcodeProtected: <password ~= nil>, lobbyEnabled: <room._data.lobbyroom ~= nil>}` as JSON (198-224).
7. PUT requires `Content-Type: application/json`, a non-empty body, a decodable JSON object, and a `passcode` key; each miss is 400 (153-173).
8. PUT compares the submitted passcode to `room:get_password()` with plain string equality and returns `{valid: true|false}` (181). The comparison is not constant time.
9. Error codes: 400 for bad params or body, 403 for token failure, 404 when the room does not exist (42-47, 111-151).

## Rust design

Port as one HTTP service in the `xmpp` crate admin API (R-xs-002, R-xs-010). Types: `RoomInfoQuery { room: String, prefix: Option<String> }`, `RoomInfoResponse { conference, passcode_protected, lobby_enabled }`, `PasscodeCheck { passcode: String }`, `PasscodeResult { valid: bool }`. Handlers are `axum` extractors calling into the room registry; the ASAP verification reuses the JWT verifier built for the SASL layer, configured per VirtualHost as fact 4 requires.

Keep the exact status-code table of fact 9 and the response shapes of facts 6 and 8; the dialplan parses these JSON bodies. Replace the bare `==` of fact 8 with a constant-time compare (docs/09-rustdesk-transport-lessons.md#3.3 pre-auth hygiene); this changes no observable wire behavior and closes a guess oracle.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): the endpoint runs once per dial-in call, not per message or packet. Costs are one room lookup, one password compare, and two small JSON encodes per request; at 10x call rate this stays negligible next to the SIP leg. The real exposure is unauthenticated brute force, which is an availability and security control (rate limiting on the route), not a throughput optimization; see the open question.

## Tests and fixtures

Port `tests/prosody/mod_muc_password_check_spec.js` (jitsi-meet:tests/prosody/mod_muc_password_check_spec.js). Fixtures under `http/room-info/`: a valid ASAP token, an expired token, a GET on a protected and an unprotected room, a lobby-enabled room, and PUT hits with correct, wrong, and missing passcode.

## Open questions

1. Who rate limits passcode guesses on this route in production (nginx, or nothing). Resolve from the docker-jitsi-meet nginx config and the jaas.cfg.lua VirtualHost block named in the header. blocked: rate limiting owner in production (nginx vs nothing) — docker-jitsi-meet nginx config + jaas.cfg.lua survey at the port
2. Whether the IVR reads `lobbyEnabled` to change call routing. Resolve from the Jigasi dialplan documentation; the module only reports the flag set by mod_muc_lobby_rooms.lua:279. blocked: IVR lobbyEnabled routing — jigasi dialplan documentation (external); the module only reports the flag
