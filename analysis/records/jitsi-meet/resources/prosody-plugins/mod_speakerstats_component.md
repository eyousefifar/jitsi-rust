---
id: jitsi-meet:resources/prosody-plugins/mod_speakerstats_component.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_speakerstats_component.lua
lang: lua
loc: 395
kind: source
subsystem: xmpp.prosody
priority: 1
target: xmpp
status: done
decision: port
risk: medium
requirements: [R-xs-007, R-xs-011, R-xs-023]
touchpoints: ["speakerstats message@http://jitsi.org/jitmeet", "faceLandmarks message@http://jitsi.org/jitmeet", "json-message (http://jitsi.org/jitmeet)", "disco#info identity type=speakerstats"]
rust_crates: [tokio, serde_json, quick-xml]
perf_items: 2
tests_to_port: ["tests/prosody/lua/speakerstats_component_spec.lua"]
fixtures_needed: ["muc/speakerstats/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_breakout_rooms.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_features_identity.lua]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Tracks dominant-speaker time and face-landmark history per occupant and serves the totals to clients. Clients push `<speakerstats>` (dominant speaker changes) and `<faceLandmarks>` messages; the component accumulates time per room and, on request or on join, answers with a `json-message` of type `speakerstats` (jitsi-meet:resources/prosody-plugins/mod_speakerstats_component.lua:1-7).

## In the system

Loaded on the conference component host (`muc_component`) plus the breakout component (`breakout.<muc_mapper_domain_base>`) (mod_speakerstats_component.lua:32-39, 357-389). The client half parses the json-message and renders the speaker stats panel (lib-jitsi-meet:modules/xmpp/xmpp.ts:559, 640, 657). The disco identity `speakerstats` is advertised through the `jitsi-add-identity` event answered by `mod_features_identity` (mod_speakerstats_component.lua:391-395; mod_features_identity.lua:1-5). Breakout rooms locate their main room through the `breakout_rooms_active`/`breakout_rooms` room data written by `mod_muc_breakout_rooms` (mod_speakerstats_component.lua:49-61).

## Behavior notes

1. Incoming `message/host` with a `<speakerstats room silence>` child flips dominant-speaker state: the previous dominant speaker is closed out, the sender becomes dominant, and `room.speakerStats['dominantSpeakerId']` tracks the current occupant JID (mod_speakerstats_component.lua:65-112). The sender must be a current occupant; anything else logs and returns false (mod_speakerstats_component.lua:91-95).
2. `<faceLandmarks room faceExpression timestamp duration>` appends to that occupant's bounded history queue (size `faceLandmarks_history_size`, default 20) (mod_speakerstats_component.lua:114-142, 40, 160).
3. `SpeakerStats:setDominantSpeaker` is the timer core, on `socket.gettime()*1000`: starting dominance stamps `_dominantSpeakerStart`; stopping adds `floor(now-start)` to `totalDominantSpeakerTime`. Silence transitions reset the start stamp instead of accumulating: silent periods never count, and un-silencing restarts the clock (mod_speakerstats_component.lua:167-194).
4. Room create initializes `room.speakerStats = {sessionId = meetingId}`; breakout creates mark `isBreakout`, `breakoutRoomId`, and the main room's meetingId as sessionId (mod_speakerstats_component.lua:208-229).
5. On occupant join (priority -1) the joiner first receives the current stats snapshot: entries with time > 0, or occupants already gone, or currently dominant, or with landmarks; the dominant speaker's running time is flushed into the snapshot before encoding. The sender is `module.host`, and focus nicks and keyless metadata entries are skipped (mod_speakerstats_component.lua:244-291).
6. The join snapshot keys each user by nick with `{displayName, totalDominantSpeakerTime, faceLandmarks[]}` (mod_speakerstats_component.lua:263-267).
7. On pre-leave the occupant's dominance is closed and the display name is stored from presence nick for later reporting (mod_speakerstats_component.lua:300-322).
8. On room destroy the component fires `send-speaker-stats` with the whole table (mod_speakerstats_component.lua:325-333).
9. Health-check rooms, admins, transcribers, and jibris are excluded from tracking (mod_speakerstats_component.lua:211, 235-240).
10. `get_main_room` caches the found main room object on the breakout room object itself (a non-serialized field, per the comment) (mod_speakerstats_component.lua:46-61).

## Rust design

Port as a per-room service in the `xmpp` crate's MUC layer (R-xs-023). Types: `SpeakerStat { total_speak_ms: u64, dominant_since: Option<Instant>, silent: bool, nick: String, display_name: Option<String>, face_landmarks: VecDeque<Landmark> }` in a `RoomSpeakerStats { session_id, is_breakout, by_occupant: HashMap<OccupantId, SpeakerStat>, current_dominant: Option<OccupantId> }`. Use one monotonic clock (`Instant`) instead of wall-clock ms; only the encoded totals are wire-visible. The join snapshot becomes a `serde_json` value with exactly the fact-6 shape; keep the null-vs-array discipline (landmarks must encode as an array, so seed with an empty Vec). The `send-speaker-stats` event (fact 8) becomes a typed channel event for the future consumer.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Incremental snapshot cache instead of a full-table scan per join | Join-time cost moves from O(occupants) encode to O(delta) | medium | Checklist items 1 and 5 (docs/10-performance-playbook.md#5): every join walks all tracked occupants and re-encodes the whole map (fact 5); at 100+ participants with a join storm (docs/10 gate M5) each join is O(n) JSON work. Cache the encoded snapshot and patch it on state change; must flush the dominant speaker's running time first |
| Cap landmark serialization cost by encoding the ring buffer lazily | Avoids copying up to 20 items per user per snapshot | low | Checklist item 1: `array(faceLandmarks:items())` copies the queue on every snapshot (fact 6) |

## Tests and fixtures

Port `tests/prosody/lua/speakerstats_component_spec.lua` (jitsi-meet:tests/prosody/lua/speakerstats_component_spec.lua): it drives `new_SpeakerStats`/`setDominantSpeaker` with a controllable clock, covering the silence transitions of fact 3. Fixtures under `muc/speakerstats/`: one captured join snapshot json-message, one dominant-speaker update message, one faceLandmarks message.

## Open questions

1. Who consumes the `send-speaker-stats` event (fact 8); no in-tree handler was found in this file's siblings. Resolve by grepping external plugin repos or jitsi-meet config before porting the event. blocked: send-speaker-stats consumers — no in-tree handler (grep); external/ops surface at deployment survey
2. Whether clients rely on `totalDominantSpeakerTime` wall-clock semantics when the host clock steps (NTP). The Rust port uses a monotonic clock; a capture-based conformance test should confirm identical totals. blocked: wall-clock vs monotonic totalDominantSpeakerTime — needs a capture-based conformance test; the port uses a monotonic clock
