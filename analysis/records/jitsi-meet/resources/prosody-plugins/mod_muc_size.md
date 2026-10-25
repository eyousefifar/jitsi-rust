---
id: jitsi-meet:resources/prosody-plugins/mod_muc_size.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_size.lua
lang: lua
loc: 265
kind: source
priority: 1
target: xmpp
subsystem: xmpp.http.room-size
status: done
decision: port
risk: medium
requirements: [R-xs-002, R-xs-010]
touchpoints: ["HTTP GET /room-size, /room, /sessions", "JWT room claims (jitsi_meet_room, jitsi_meet_domain)", "XEP-0172 nick presence child"]
rust_crates: [tokio, axum, serde_json, jsonwebtoken]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_size_spec.js"]
fixtures_needed: ["http/room-size/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

HTTP read endpoints for external services: room occupancy count, occupant details, and total client sessions. The header says they target trusted internal services such as monitoring, over a controlled network path; without token verification they carry no authentication (jitsi-meet:resources/prosody-plugins/mod_muc_size.lua:1-9).

## In the system

Routes register on the module host over `util.async` (jitsi-meet:resources/prosody-plugins/mod_muc_size.lua:258-265). Verification uses `token/util.lib.lua` (`Util.new`, `process_and_verify_token`, `verify_room`), the same verifier family as the mod_auth_token record (112-113, 141, 147). `build_room_address`, `is_focus`, and `get_room_from_jid` come from `util.lib.lua`, with inline fallbacks in this file when the library fails to load (59-94). Consumers are external; no in-tree caller was found (unverified beyond the header).

## Behavior notes

1. `GET /room-size?room=<name>&domain=<base>[&subdomain=<sub>][&token=<jwt>]` returns `{"participants": N}` and 404 for an unknown room (jitsi-meet:resources/prosody-plugins/mod_muc_size.lua:22-24, 161-199).
2. The count is the total occupant count minus 1 whenever the count exceeds 1, assuming the single hidden focus occupant; a focus-less room of 3 therefore reports 2 (182-198).
3. `GET /room` returns a JSON array of `{jid, email, display_name}`, one entry per occupant session, skipping occupants whose nick ends in `/focus` (26-29, 230-242). `display_name` reads the XEP-0172 `nick` child of the session presence, `email` the plain `email` child; both default to `""` (234-235). The computed `participant_count` here is unused in the response (229, 251-253).
4. `GET /sessions` returns the count of `prosody.full_sessions` keys as a plain integer string, with no auth ever (31-33, 262).
5. The room address builds as `room@[sub]@<muc_mapper_domain_prefix>.<domain>`, prefix defaulting to `conference` (35-36, 52-54, 80-86, 171).
6. Token verification is controlled by `enable_roomsize_token_verification` (default false). Disabled means every request passes (125-128). Enabled with no token gives 403; enabled with an unloadable token library aborts module load (116-119, 134-137).
7. When enabled, the token must pass `process_and_verify_token` and `verify_room` against the built room address; the log line shows the signature-stripped token, the room claim, and the domain claim (139-152).
8. Missing query string returns 400 (162-164, 205-207). `parse` is a simple `k=v` splitter with no URL decoding, unlike the formdecode used in the mod_muc_password_check record (98-106).

## Rust design

Port as three read handlers on the `xmpp` crate admin HTTP service (R-xs-002, R-xs-010). Types: `RoomSizeResponse { participants: u32 }`, `OccupantInfo { jid, email, display_name }`, `SessionsResponse(u32)`. The handlers read the room registry and session table; the JWT path reuses the SASL-layer verifier plus a `verify_room(room_claims, room_address)` helper mirroring `token/util.lib.lua`. Keep facts 2, 3, and 8 exactly: the minus-one count rule, the per-session entries, and the non-decoding query parser, because external scripts match on these shapes. The focus filter is a nick-suffix check, which ports directly.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): each request walks one room's occupant table or counts one map, both O(occupants); callers are monitoring systems at human rates. The only unbounded input is `/sessions` over `prosody.full_sessions`, a map-size read, which is O(1) in the port. The upstream double iteration in `/room` (count then list, mod_muc_size.lua:229-242) collapses into one pass.

## Tests and fixtures

Port `tests/prosody/mod_muc_size_spec.js` (jitsi-meet:tests/prosody/mod_muc_size_spec.js). Fixtures under `http/room-size/`: a two-occupant room returning `{"participants":1}`, a room with a hidden session producing two `/room` entries, a 404, and a token-verified request with a wrong-room token.

## Open questions

1. Whether any deployed caller depends on the per-session (not per-occupant) duplication of fact 3 when a client has multiple resources. Resolve by identifying the monitoring consumer or by capturing production responses. blocked: per-session duplication consumers — identify the monitoring consumer or capture production traffic
2. Whether the minus-one rule of fact 2 needs a focus-present guard in the port. Parity says keep it; resolve with the spec's expectations. blocked: minus-one focus guard — resolve with the spec expectations (spec in corpus) at the port
