---
id: jitsi-meet:resources/prosody-plugins/mod_muc_cleanup_backend_services.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_muc_cleanup_backend_services.lua
lang: lua
loc: 82
kind: source
priority: 1
target: xmpp
subsystem: xmpp.muc.lifecycle
status: done
decision: port
risk: medium
requirements: [R-xs-010]
touchpoints: ["muc-occupant-joined", "muc-occupant-left", "muc-room-destroyed"]
rust_crates: [tokio]
perf_items: 0
tests_to_port: ["tests/prosody/mod_muc_cleanup_backend_services_spec.js"]
fixtures_needed: ["muc/lifecycle/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jibri:src/main/kotlin/org/jitsi/jibri/JibriManager.kt]]"
---
## Purpose

Destroys a conference room 20 seconds (config `services_empty_meeting_timeout`) after the last regular participant leaves and only Jibri recorders or transcribers remain (jitsi-meet:resources/prosody-plugins/mod_muc_cleanup_backend_services.lua:1-5, 28).

## In the system

It loads on the main MUC component. Backend-service identity comes from `util.is_jibri`, `util.is_transcriber`, `util.is_admin` (mod_muc_cleanup_backend_services.lua:23-26; util.lib.lua:639, 598, 769). Jibri joins with `recorder@recorder.`-prefixed JIDs and transcribers with `transcriber@recorder.` prefixes (header 7-12; util.lib.lua:592-599). The breakout flag `room._data.breakout_rooms_active` is set by `mod_muc_breakout_rooms` (fact below; mod_muc_breakout_rooms.lua:226).

## Behavior notes

1. On `muc-occupant-joined` (priority -100) a regular joiner stops and clears the room's `empty_destroy_timer` (mod_muc_cleanup_backend_services.lua:30-43).
2. Healthcheck rooms and admin joins skip the join handler (mod_muc_cleanup_backend_services.lua:34-36).
3. On `muc-occupant-left` (priority -100) the handler skips when the leaver is an admin, a jibri, a transcriber, or when `room._data.breakout_rooms_active` is set (mod_muc_cleanup_backend_services.lua:45-51).
4. It scans remaining occupants; any non-backend occupant cancels the destroy path (mod_muc_cleanup_backend_services.lua:53-59).
5. When only backend services remain, it starts a one-shot timer that destroys the room with reason `Empty room with recording and/or transcribing.` unless `room.destroying` is already set (mod_muc_cleanup_backend_services.lua:61-72).
6. On `muc-room-destroyed` (priority 1) the timer is stopped and cleared (mod_muc_cleanup_backend_services.lua:76-82).
7. `is_healthcheck_room` is referenced without a local import at mod_muc_cleanup_backend_services.lua:34; resolution depends on Prosody's shared plugin environment (`unverified`). The port must bind it explicitly.

## Rust design

Port as a room-lifecycle timer in the `xmpp` crate room task: `EmptyRoomSweeper { timeout: Duration }`. On occupant leave, the room task classifies the leaver and remaining roster; when only backend roles remain it schedules `destroy` after the timeout, and any regular join cancels it. Use the room actor's single-threaded loop so timer and roster are race-free by construction (upstream comments order handlers to be last at priorities -100, facts 1-3).

## Performance opportunities

none applies. Checklist (docs/10-performance-playbook.md#5): one roster pass per occupant leave, one timer per room at most. Joins and leaves are rare next to media or chat traffic.

## Tests and fixtures

Port `tests/prosody/mod_muc_cleanup_backend_services_spec.js` (jitsi-meet:tests/prosody/mod_muc_cleanup_backend_services_spec.js). Fixtures in `muc/lifecycle/`: a recorder-only leftover room destroyed after the timeout, and a regular rejoin that cancels it.

## Open questions

1. Whether `room.destroying` is set by Prosody core before `destroy` completes, which decides if the guard in fact 5 is redundant. Resolve by reading the vendored Prosody core when the room-destroy port lands. resolved: Prosody core is in the clone: room.destroying is set inside room:destroy (plugins/muc/mod_muc.lib.lua destroy path) before the destroy completes, so the guard is NOT redundant — cite the core file at the room-destroy port
