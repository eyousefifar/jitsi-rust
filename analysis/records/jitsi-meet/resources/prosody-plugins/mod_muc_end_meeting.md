---
id: jitsi-meet:resources/prosody-plugins/mod_muc_end_meeting.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_end_meeting.lua
lang: lua
loc: 158
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.lifecycle
status: done
decision: port
risk: medium
requirements: [R-xs-007, R-xs-023]
touchpoints: ["HTTP POST /end-meeting", "MUC room destroy with alternate venue", "ASAP system token"]
rust_crates: [axum, jsonwebtoken]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_end_meeting_spec.js"]
fixtures_needed: ["jwt/system-token/", "muc/lifecycle/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_cleanup_backend_services.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---
## Purpose

An internal HTTP `POST /end-meeting` endpoint that destroys a MUC room after verifying an ASAP system token. With `silent-reconnect=true` the destroy carries an alternate-venue JID so clients reconnect silently instead of showing the meeting-ended screen (jitsi-meet:resources/prosody-plugins/mod_muc_end_meeting.lua:16-37).

## In the system

It is a global module (`module:set_global`, mod_muc_end_meeting.lua:40) that attaches its HTTP route to the main VirtualHost through `module.add_host` (mod_muc_end_meeting.lua:137-158). Token verification reuses `token/util.lib.lua` `process_and_verify_token` with the key server from `prosody_password_public_key_repo_url` (mod_muc_end_meeting.lua:58-62, 142-145). Room lookup and address rewriting come from util.lib.lua:71, 94, 130. The destroy path is the same MUC destroy that `mod_muc_cleanup_backend_services` triggers programmatically.

## Behavior notes

1. Without `prosody_password_public_key_repo_url` the endpoint disables itself (mod_muc_end_meeting.lua:58-62).
2. Missing query or missing `conference` parameter answers 400 (mod_muc_end_meeting.lua:86-99).
3. The `Authorization` header must exist and start with `Bearer `; anything else answers 401 (mod_muc_end_meeting.lua:102-112).
4. Token verification runs the JWT pipeline on a synthetic session with only `auth_token` set; failure answers 401 (mod_muc_end_meeting.lua:67-81, 114-116).
5. Unknown room answers 404 (mod_muc_end_meeting.lua:118-121).
6. `silent-reconnect=true` destroys with the internal room JID as alternate venue; otherwise the venue JID is nil and the reason is `The meeting has been terminated` (mod_muc_end_meeting.lua:123-129).
7. Success answers 200 and bumps `muc_end_meeting_success`; every request bumps `muc_end_meeting_rate` (mod_muc_end_meeting.lua:64-65, 131-132).
8. The system token is intentionally room-agnostic: there is no room claim check (mod_muc_end_meeting.lua:8-14).

## Rust design

Port as an axum route on the `xmpp` crate admin HTTP service (R-xs-007). Handler: parse query, verify the system token with the ASAP verifier shared with `mod_muc_jigasi_invite` and `mod_muc_kick_participant`, then send `RoomCommand::Destroy { alternate_venue: Option<Jid>, reason }` to the room actor. Error mapping follows facts 2-5 exactly. The alternate-venue destroy must produce the same `alternate-venue` element clients already handle.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one HTTP request per operator action. JWT verify is the only cost and the ASAP key cache in the token util covers it.

## Tests and fixtures

Port `tests/prosody/mod_muc_end_meeting_spec.js` (jitsi-meet:tests/prosody/mod_muc_end_meeting_spec.js). Fixtures: a valid system token (separate keypair from login tokens, header 20-23), a login token that must fail, and a destroy plus silent-reconnect destroy capture in `muc/lifecycle/`.

## Open questions

1. Which backend services call `/end-meeting` in production and whether they rely on the 404 body shape. Resolve by checking jitsi-meet-prosody-provisioning or sibling repos. blocked: backend /end-meeting consumers — jitsi-meet-prosody-provisioning is a missing clone; resolve at deployment survey
