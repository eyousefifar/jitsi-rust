---
id: jitsi-meet:resources/prosody-plugins/mod_system_chat_message.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_system_chat_message.lua
lang: lua
loc: 170
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: medium
requirements: [R-xs-002, R-xs-007]
touchpoints: ["json-message (http://jitsi.org/jitmeet)", "ASAP system token"]
rust_crates: [tokio, axum, serde_json, jsonwebtoken]
perf_items: 0
tests_to_port: ["tests/prosody/mod_system_chat_message_spec.js"]
fixtures_needed: ["http/system-chat/", "jwt/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/token/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_test_observer_http.lua]]"
---
## Purpose

Internal HTTP endpoint `POST /send-system-chat-message` that delivers private system chat messages to specific participants of a MUC room. Authenticated with a dedicated ASAP system token (separate key set from login tokens); a valid token authorizes action on any room (jitsi-meet:resources/prosody-plugins/mod_system_chat_message.lua:1-24).

## In the system

Verification reuses `token/util.lib.lua` (`Util:process_and_verify_token`) on a synthetic session, but with the key server overridden to `prosody_password_public_key_repo_url` so login tokens are never accepted (mod_system_chat_message.lua:50-68, 70-84; token/util.lib.lua:267-269). Stanza construction and room lookup come from `util.lib.lua` (`room_jid_match_rewrite`, `get_room_from_jid`, `async_handler_wrapper`). The test mock key server routes live in `mod_test_observer_http.lua` (`/test-observer/system-asap-keys/`, mod_test_observer_http.lua:33-47, 153-166).

## Behavior notes

1. Without `prosody_password_public_key_repo_url` the module disables itself at load (mod_system_chat_message.lua:61-66).
2. Request contract: JSON body with `room`, `connectionJIDs` (full JIDs), `message`, optional `displayName`. Missing pieces, empty body, or a non-JSON content type give 400 (mod_system_chat_message.lua:26-35, 92-113).
3. Unknown room gives 404 after the multidomain rewrite of the room JID (mod_system_chat_message.lua:115-121).
4. The Authorization header must exist and start with `Bearer `; anything else is 401, then the token is verified with the system key set (mod_system_chat_message.lua:124-138).
5. Each target JID gets an untyped `<message>` stanza from the room JID with a `<json-message xmlns='http://jitsi.org/jitmeet'>` payload `{type:'system_chat_message', message, displayName}`, routed through the room (`room:route_stanza`) (mod_system_chat_message.lua:140-156).
6. Success is 200 even when a target JID is not an occupant; routing per JID is best-effort (mod_system_chat_message.lua:146-158).

## Rust design

Port as an authenticated route on the `xmpp` crate's internal HTTP listener (R-xs-007). Types: `SystemChatRequest { room: RoomJid, targets: Vec<FullJid>, message: String, display_name: Option<String> }`. Auth: one middleware that verifies the Bearer token with the system key set via the shared `token/util` port, scoped to a separate `Verifier` instance configured with the system key URL (fact: key-set separation). Emit MUC private messages through the room router with the exact payload of fact 5 so clients see the same `json-message`.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): backend-driven, low-rate endpoint. The heaviest step is one RSA verification plus one JSON encode per call.

## Tests and fixtures

Port `tests/prosody/mod_system_chat_message_spec.js` (jitsi-meet:tests/prosody/mod_system_chat_message_spec.js): happy path to two occupants, 400/401/404 branches, login-token rejection. Fixtures under `http/system-chat/` (request/response pairs) and `jwt/` (a system token signed by the test system key of mod_test_observer_http).

## Open questions

1. Whether the emitted stanza should carry `type='chat'`; upstream sends an untyped message, and clients may render untyped room messages differently. Resolve by observing a real delivery in the integration test before porting. Unverified. blocked: untyped vs type='chat' delivery — observe a real delivery in the integration environment
