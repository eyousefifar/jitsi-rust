---
id: jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua
repo: jitsi-meet
path: resources/prosody-plugins/mod_jibri_session.lua
lang: lua
loc: 127
kind: source
priority: 1
target: xmpp
subsystem: xmpp.jibri.session
status: done
decision: port
risk: medium
requirements: [R-xs-024, R-xs-025]
touchpoints: ["jibri IQ (http://jitsi.org/protocol/jibri) attribute app_data"]
rust_crates: [serde_json, tracing]
perf_items: 0
tests_to_port: ["tests/prosody/mod_jibri_session_spec.js"]
fixtures_needed: ["muc/jibri-session/"]
links:
  - "[[jitsi-meet:resources/prosody-plugins/util.lib.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_filter_iq_jibri.lua]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_jitsi_permissions.lua]]"
  - "[[lib-jitsi-meet:modules/recording/JibriSession.ts]]"
  - "[[[[docker-jitsi-meet:prosody/rootfs/defaults/conf.d/jitsi-meet.cfg.lua]]]]"
---

## Purpose

Outbound IQ filter that enriches a client's jibri `start` IQ with recording metadata before the MUC routes it to the focus occupant. It writes the sender's identity into `app_data.file_recording_metadata.initiator` and the room's meetingId into `...conference_details.session_id`, replacing anything the client sent (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:1-29).

## In the system

The module hooks `pre-iq/full` on every client virtual host (mod_jibri_session.lua:127). The client sends the start IQ to `room@muc/focus` through `JibriSession.ts` (lib-jitsi-meet:modules/recording/JibriSession.ts:313-321), and jicofo copies `app_data` into the start IQ it sends to jibri, so the metadata reaches jibri regardless of which prosody jicofo uses (mod_jibri_session.lua:22-23). The room lookup uses `util.room_jid_match_rewrite` and `get_room_from_jid` for multidomain forms (lines 35-36, 50). The granted-context fallback fields are the ones `mod_jitsi_permissions.lua` sets (mod_jitsi_permissions.lua:123-132). `mod_filter_iq_jibri.lua` runs on the same hook and gates the same stanza family.

## Behavior notes

1. Only jibri IQs with action `start` (case-insensitive) are touched; other IQs and other actions pass unchanged (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:44-47).
2. The room comes from the IQ `to`, never from the jibri `room` attribute; an IQ not addressed to a room on this prosody passes untouched (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:17-20, 49-54).
3. `app_data` must decode as JSON; a decode error leaves the original untouched and logs a warning (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:56-63).
4. Valid JSON that is not an object (null, number, string, boolean) is replaced with an empty object; a non-object `file_recording_metadata` is reset the same way (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:64-84).
5. `conference_details.session_id` is set from `room._data.meetingId` when present, otherwise removed with a warning (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:86-93).
6. `initiator.id` comes from `context.user.id` or falls back to `granted_jitsi_meet_context_user_id`; `initiator.group` from `context.group` or the granted group (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:95-107).
7. If the final JSON encode fails (cjson cannot encode NaN, Infinity, 1e999), the module keeps only `conference_details` and `initiator` and drops the client payload, so a client can never smuggle its own initiator or session_id (jitsi-meet:resources/prosody-plugins/mod_jibri_session.lua:112-124).

## Rust design

Port as the jibri stage of the outbound IQ filter chain (R-xs-024), after the `mod_filter_iq_jibri.lua` stage. The typed model makes the sanitize rules of facts 3-7 structural: `JibriAppData` is a `serde_json::Map`; the port parses into `serde_json::Value`, rejects non-objects by rebuilding, and writes `initiator` and `conference_details` from server state. Serialize with `serde_json` and map the unencodable-number case to the same drop-client-payload fallback.

`session_id` reads the meetingId from the room state port of `mod_muc_meeting_id.lua` (R-xs-025 integration point).

## Performance opportunities

none applies. One JSON decode and encode per recording start, a rare operator action.

## Tests and fixtures

Port `tests/prosody/mod_jibri_session_spec.js`. Fixtures under `muc/jibri-session/`: a start IQ without app_data, one with client-supplied initiator that must be overwritten, one with non-object app_data and file_recording_metadata, one for a room without meetingId, and the NaN-encode fallback.

## Open questions

none.
