---
id: jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_conference_duration.lua
lang: lua
loc: 51
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.disco
status: done
decision: port
risk: low
requirements: [R-xs-010, R-xs-004]
touchpoints: ["muc#roominfo_created_timestamp disco#info form field", "disco#info identity type=conference_duration (deprecated)"]
rust_crates: [quick-xml, chrono]
perf_items: 0
tests_to_port:
  - "tests/prosody/mod_conference_duration_spec.js"
fixtures_needed: ["disco/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_meeting_id.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---

## Purpose

Marks the moment a MUC room first reaches two occupants and serves that timestamp in the room's disco#info, so clients can show how long the conference has run (jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua:1-3).

## In the system

Loaded with the `main_muc` option naming the conference MUC host (jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua:7-11). The client reads the field in `ChatRoom` alongside the meeting id from `mod_muc_meeting_id` and emits `CONFERENCE_TIMESTAMP_RECEIVED` (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:679-687).

## Behavior notes

1. On `muc-occupant-joined` (priority -1) the module counts occupants and, when the count is greater than 1 and no timestamp exists, stores `room.created_timestamp` as milliseconds since epoch (jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua:23-34, 43).
2. The timestamp is set once per room object lifetime; a room that drops back to one occupant and grows again keeps the original value (jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua:30-32).
3. `muc-disco#info` gains a `muc#roominfo_created_timestamp` `text-single` form field with the stored value, or an empty string when unset (jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua:14-21, 38-40).
4. A deprecated disco identity `component`/`conference_duration` is registered on the `conference_duration_component` host, defaulting to `conferenceduration.<module host>`; the module header marks it for removal (jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua:46-51).

## Rust design

Port as a small MUC plugin of the `xmpp` crate (R-xs-010): one field on `Room` (`created_timestamp: Option<i64>`, millis), set in the occupant-joined hook when the occupant count crosses 1, and one form field appended to the room's disco#info response (R-xs-004). Keep the empty-string value for an unset timestamp because the client branches on field presence, not value (lib-jitsi-meet:modules/xmpp/ChatRoom.ts:682-687).

Drop the deprecated identity of fact 4 only after confirming no deployed client probes `conferenceduration.<domain>`; keep it as a config-gated no-op otherwise.

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one occupant count per join and one extra form field per room disco#info. The upstream count walks all occupants per join (jitsi-meet:resources/prosody-plugins/mod_conference_duration.lua:27), which is O(n) per join at 100+ endpoints; the Rust MUC core already maintains an occupant count, so the port reads it instead of iterating. That is a design simplification, not an accepted optimization.

## Tests and fixtures

Port `tests/prosody/mod_conference_duration_spec.js` (jitsi-meet:tests/prosody/mod_conference_duration_spec.js). Fixtures under `disco/`: a room disco#info reply containing the `muc#roominfo_created_timestamp` field for a two-occupant room, and the same reply with an empty value for a single-occupant room.

## Open questions

none.
