---
id: jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_audio_translation_component.lua
lang: lua
loc: 697
kind: source
priority: 1
target: xmpp
subsystem: xmpp.component.audio-translation
status: done
decision: port
risk: medium
requirements: [R-xs-007, R-xs-023]
touchpoints: ["audio-translation (http://jitsi.org/jitmeet)", "translation-listeners (http://jitsi.org/jitmeet)", "disco#info identity type=audio-translation", "room-metadata-changed event"]
rust_crates: [tokio, serde_json, quick-xml, tracing]
perf_items: 0
tests_to_port:
  - "tests/prosody/mod_audio_translation_component_spec.js"
fixtures_needed: ["audio-translation/", "room-metadata/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/mod_room_metadata_component.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---
## Purpose

Component that collects per-receiver live-translation subscriptions and exposes them two ways: an aggregate `senderId -> [languages]` map to jicofo through RoomMetadata, and a directed `translation-listeners` push to each sender telling it which receivers translate it (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:1-61).

## In the system

The component binds on its own host with options `muc_component` (conference MUC) and optional `breakout_rooms_component` (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:95-113). It shares room lookup and permission helpers with `util.lib.lua` (`get_room_by_name_and_subdomain` at util.lib.lua:147, `get_occupant_by_real_jid` at util.lib.lua:165, `is_feature_allowed` at util.lib.lua:295). Publishing goes through the main MUC host module: it writes `room._data.audioTranslationRequests` and fires `room-metadata-changed`, which `mod_room_metadata_component` broadcasts (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:396-400). jicofo consumes the aggregate in `JitsiMeetConferenceImpl.audioTranslationRequestsChanged` and feeds `ConferenceTranslationManager` (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:3087-3100). Clients discover the component by the disco identity type `audio-translation` (xmpp.ts:652) and send deltas from `JitsiConference._sendTranslationRequestStanza` (lib-jitsi-meet:JitsiConference.ts:2399-2417).

## Behavior notes

1. Inbound wire form: `<message to="{component}"><audio-translation xmlns='http://jitsi.org/jitmeet'>{json}</audio-translation></message>`. The JSON is a delta map `senderId -> language`, where `""` removes and a language adds or replaces (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:7-21, 529-535; client sender JitsiConference.ts:2413-2416).
2. The sender must resolve to an occupant of some room, found by fanning the real JID from the main room into breakout rooms. Not an occupant replies `auth/forbidden`; no main room replies `cancel/item-not-found` (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:541-562).
3. Room gating: when `audioTranslation.enabled == false` in the room metadata the message is a silent no-op. A missing key means enabled (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:188-199, 567-570).
4. Subscription permission: everyone may subscribe unless the JWT features map sets `live-translation-subscribe` to false; denial replies `auth/forbidden` (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:201-214, 572-577).
5. Delta validation is atomic: each senderId must be 8 hex digits, each language alphabetical and at most 20 chars; a missing sender occupant yields `cancel/item-not-found`; a bad entry yields `modify/bad-request` and rejects the whole delta (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:216-289).
6. A receiver holds at most `audio_translation_max_subscriptions` distinct subscriptions; exceeding replies `cancel/policy-violation` (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:111, 262-270). The client enum maps these four conditions (lib-jitsi-meet:JitsiAudioTranslationErrors.ts:7-22).
7. The component stays silent on success; the client tags requests with ids and drops them after a grace period (lib-jitsi-meet:JitsiConference.ts:2401-2411).
8. Publishing is debounced (default 0.5 s) and deduplicated against the last published JSON pair (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:113, 377-385, 463-478).
9. While gated (disabled or a `jitsi-audio-translation-allow-publish` veto) the aggregate publishes as cleared, so jicofo stops translation, and the receivers' own subscriptions stay in memory for a re-enable (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:356-400).
10. `audioTranslationRequests` lands on `room._data`, which only reaches admin (jicofo) occupants; `audioTranslationListenerCounts` lands in `jitsiMetadata` and is client-visible, counts only (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:82-88, 396-398).
11. The directed push sends a sorted JSON array of receiver ids to each dirty sender, empty array means none; an empty list also forces `[]` because util.json would emit `{}` (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:426-459).
12. Occupant leave prunes the leaver as receiver and as sender from both maps, then schedules a publish; the same hook runs on the breakout MUC (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:481-516, 609-611, 633-635).
13. The component registers a disco identity named `audio-translation` on the main virtual host through the `jitsi-add-identity` event, which `mod_features_identity` serves (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:674-677).
14. Writes to the `audioTranslation` metadata key are gated by `jitsi-metadata-allow-moderation`: the actor must satisfy the `live-translation` permission (moderators by default) and the stored value is sanitized to `{ enabled = bool }` (jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua:679-696).

## Rust design

Port as an internal service of the `xmpp` crate (R-xs-007), one task per room keyed by room JID. State: `RoomTranslationState { receivers: HashMap<ReceiverId, HashMap<SenderId, Language>>, listeners_by_sender: HashMap<SenderId, HashSet<ReceiverId>>, dirty: HashSet<SenderId>, last_published: Option<(Json, Json)>, publish_scheduled: bool }`. Keep the three upstream invariants: atomic delta application on a copy (fact 5), lockstep inverted map (fact 11), debounce before publish (fact 8).

Wire handling: a stanza router entry for messages to the component host extracts the `audio-translation` child and maps validation failures to the exact stanza error pairs of facts 2, 5, 6. The publish path calls the metadata service's `room_metadata_changed(room)` instead of the Lua event, and the gate calls the moderation-gate hook with the same false-deny, sanitize-to-`{enabled}` semantics of fact 14. Disco identity `audio-translation` registers on the main vhost (fact 13).

Debounce uses a `tokio::time::sleep` per room that resets only when not already scheduled, matching the upstream semantics of one publish per burst, not a trailing window.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10-performance-playbook.md#5): the component is per-user-action, not per-packet. Upstream already implements the two big wins: the debounced single publish per burst (fact 8) and the inverted map that makes the directed push proportional to what changed (fact 11). At 10x scale `compute_aggregate` is O(total subscriptions) per publish, bounded by the debounce; with the default unlimited subscription cap this is the first thing to measure, not to pre-optimize. |

## Tests and fixtures

Port `tests/prosody/mod_audio_translation_component_spec.js` (jitsi-meet:tests/prosody/mod_audio_translation_component_spec.js). Fixtures under `audio-translation/`: a valid delta message and its accepted state, each of the four error replies with a stock client error stanza, a `translation-listeners` push with a two-element array and one with `[]`, and a `room-metadata-changed` broadcast containing `audioTranslationRequests` visible only to the admin occupant.

## Open questions

1. Does jicofo read `audioTranslationListenerCounts` at all, or only clients? Grep found no jicofo use; resolve when porting the focus translation manager. resolved: no jicofo consumer (grep over jicofo = 0 hits); the counts are a client-surface feature — the xmpp crate relays them
2. Whether `is_enabled` should read room metadata live or subscribe to `jitsi-metadata-updated` for the key (upstream does both, lines 615-625); the Rust port needs one authority for the flag. blocked: port design decision: one authority for is_enabled (live read vs event subscription) at the xmpp crate av-moderation/metadata module; upstream does both (lines 615-625)
