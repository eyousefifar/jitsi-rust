---
id: jitsi-meet:resources/prosody-plugins/mod_muc_limit_messages.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_limit_messages.lua
lang: lua
loc: 109
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.policy
status: done
decision: port
risk: low
requirements: [R-xs-010, R-xs-024]
touchpoints: ["MUC groupchat message", "json-message (http://jitsi.org/jitmeet)", "muc_limit_messages_count config"]
rust_crates: []
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_limit_messages_spec.js"]
fixtures_needed: ["muc/policy/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_rate_limit.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
---

## Purpose

Caps the total number of messages a room accepts with `muc_limit_messages_count`. The first message above the cap is rejected and a one-time announcement is broadcast; all later messages fail with `cancel/not-allowed` (jitsi-meet:resources/prosody-plugins/mod_muc_limit_messages.lua:1-8, 82-98).

## In the system

It loads on the MUC component and hooks `message/full` and `message/bare` at priority -1, after the default-priority `filter_messages` module, so filtered messages never consume cap slots (mod_muc_limit_messages.lua:101-107). Room resolution uses `util.get_room_by_name_and_subdomain` (mod_muc_limit_messages.lua:14, 59; util.lib.lua:147). `muc_limit_messages_check_token = true` lets any authenticated session lift the cap for the room permanently (mod_muc_limit_messages.lua:66-69).

## Behavior notes

1. Without `muc_limit_messages_count` the module disables itself (mod_muc_limit_messages.lua:25-28).
2. Non-groupchat messages without a body pass through; groupchat messages without a body pass only when they are poll answers (json-message containing `answer-poll`) (mod_muc_limit_messages.lua:37-49).
3. Sessions without `jitsi_web_query_room` pass through, including visitor messages over s2sin whose limits are enforced on the visitor node (mod_muc_limit_messages.lua:51-56).
4. An authenticated session with `check_token` set flips `room._muc_messages_limit = false`, disabling the cap for everyone in that room (mod_muc_limit_messages.lua:66-74).
5. The counter `room._muc_messages_limit_count` increments per counted message (mod_muc_limit_messages.lua:76-80).
6. Exactly at `count + 1` the module broadcasts a groupchat announcement `The message limit for the room has been reached. Messaging is now disabled.` and sets the limit flag (mod_muc_limit_messages.lua:83-92).
7. Messages after the flag is set get `cancel/not-allowed` with the announcement text and stop processing (mod_muc_limit_messages.lua:94-98).
8. `config-reloaded` reloads the options (mod_muc_limit_messages.lua:19-23, 109).

## Rust design

Port as a message gate in the `xmpp` crate room task (R-xs-024). State: `MessageLimit { cap: u64, counted: u64, lifted: bool, announced: bool }` per room. Exemptions (facts 2-3) run before counting; the announcement is one broadcast at the crossing message. Authenticated lift (fact 4) is an explicit flag set by the auth check. Errors keep `not-allowed` with the same text for client parity.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one integer add and one compare per chat message; chat is low-rate next to presence. The port keeps the counter as a plain integer in room state with no locks because the room task is single-threaded.

## Tests and fixtures

Port `tests/prosody/mod_muc_limit_messages_spec.js` (jitsi-meet:tests/prosody/mod_muc_limit_messages_spec.js). Fixtures in `muc/policy/`: a cap-crossing message with the announcement, a post-cap rejection, an answer-poll exemption, and a token-lifted room.

## Open questions

none.
