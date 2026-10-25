---
id: lib-jitsi-meet:JitsiConferenceEventManager.ts
repo: lib-jitsi-meet
path: JitsiConferenceEventManager.ts
lang: ts
loc: 775
kind: source
priority: 0
target: client
subsystem: client.conference
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["jitsi-participant-metadata presence", "avmoderation presence", "room-metadata presence"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEvents.ts]]"
  - "[[lib-jitsi-meet:modules/util/EventEmitterForwarder.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/AVModeration.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

`JitsiConferenceEventManager` wires every lower-layer event to the `JitsiConference` state machine and its public event emitter. It has four setup passes: XMPP (Jingle callbacks, AV moderation, visitors), chat room (presence, errors, moderation), RTC (tracks, dominant speaker, bridge channel), and statistics (audio levels, byte-sent stats).

## In the system

The `JitsiConference` constructor creates it and `_init` calls `setupXMPPListeners` first (lib-jitsi-meet:JitsiConference.ts:435, 645). `_init` then calls `setupRTCListeners` (JitsiConference.ts:715), `setupChatRoomListeners` and `setupStatisticsListeners` (JitsiConference.ts:770-774). `leave()` calls `removeXMPPListeners`; room and RTC listeners die with the room and RTC objects (JitsiConference.ts:3080-3106). Two plumbing helpers exist: `_addConferenceXMPPListener` stores listener refs for removal (JitsiConferenceEventManager.ts:57-60), and `EventEmitterForwarder` re-emits chat room events on the conference emitter, optionally renaming and appending a constant argument (lib-jitsi-meet:modules/util/EventEmitterForwarder.ts, unverified internals).

## Behavior notes

1. Focus mute requests (`AUDIO_MUTED_BY_FOCUS`, `VIDEO_MUTED_BY_FOCUS`, `DESKTOP_MUTED_BY_FOCUS`) store the actor jid, call the RTC mute, and only set the `*MutedByFocus` flag after the promise resolves; failure clears the actor and logs (JitsiConferenceEventManager.ts:83-153).
2. MUC join triggers `conference._onMucJoined`, resets `isJvbConnectionInterrupted`, and replays every `connectionTimes` key as an analytics event (JitsiConferenceEventManager.ts:171-196).
3. Join and connection failures map one-to-one to `CONFERENCE_FAILED` with the error constants of `JitsiConferenceErrors`: room join/connect, not-allowed, members-only, max users, time limit, password required, authentication required, bridge down, reservation error, graceful shutdown, MUC destroyed, denied access (JitsiConferenceEventManager.ts:210-264, 362-364).
4. `FOCUS_LEFT` sends a focus-left analytics event and fails the conference with `conference.focusLeft` (JitsiConferenceEventManager.ts:275-281).
5. `TRACK_OWNER_SET` implements SSRC rewriting on the client: when a remapped track changes owner or source name, it emits `TRACK_REMOVED` then `TRACK_ADDED` with the new owner, source name, and video type (JitsiConferenceEventManager.ts:198-208). This pairs with the `VIDEO_SSRCS_REMAPPED` and `AUDIO_SSRCS_REMAPPED` RTC events that call `processSourceMap` on the JVB session (JitsiConferenceEventManager.ts:593-599).
6. Dominant speaker: the handler deduplicates on `(dominant, silence)`, emits the conference event, sends a dominant-speaker presence event to the MUC when the local user is dominant, and maintains the top-5 speaker list (`SPEAKERS_AUDIO_LEVELS`) on statistics (JitsiConferenceEventManager.ts:543-574).
7. `ROOM_METADATA_UPDATED` applies `startMuted` by setting the by-focus flags plus the start-muted policy, applies `recording.isTranscribingEnabled`, and feeds `services` (TURN credentials) into the Jingle layer (JitsiConferenceEventManager.ts:507-525). Presence-based `startmuted` is the legacy path (lib-jitsi-meet:JitsiConference.ts:4583-4594).
8. `ENDPOINT_MESSAGE_RECEIVED` from the bridge channel routes the sender `transcriber` to `NON_PARTICIPANT_MESSAGE_RECEIVED`; unknown participants are dropped with a warning (JitsiConferenceEventManager.ts:609-631). MUC JSON messages take the same split, but unknown senders emit `NON_PARTICIPANT_MESSAGE_RECEIVED` (JitsiConferenceEventManager.ts:476-490).
9. Byte-sent stats feed `track.onByteSentStatsReceived` per audio SSRC, skipped entirely in `startSilent` mode (JitsiConferenceEventManager.ts:679-691).
10. Jingle callbacks are direct conference method calls: `CALL_INCOMING` to `onIncomingCall`, `CALL_ACCEPTED` to `onCallAccepted`, `TRANSPORT_INFO` to `onTransportInfo`, `CALL_ENDED` to `onCallEnded` (JitsiConferenceEventManager.ts:700-711).
11. `CLIENT_REQUIREMENTS_RECEIVED` re-emits as `CLIENT_REQUIREMENTS_NOT_MET`; visitors messages and rejection are forwarded verbatim (JitsiConferenceEventManager.ts:752-758).

## Rust design

No port. Behavior reference. The useful pattern for a Rust client or headless test client is the event-forwarding table: one mapping from internal event to public event plus constant argument. In Rust this becomes a match arm per row instead of hundreds of closures, and the error-mapping table of fact 3 becomes a `HashMap<ServerEvent, ConferenceError>`. The dedup and side effects of facts 1, 5, and 6 must be preserved exactly in any reimplementation, because the UI and the server both observe them.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Route bridge-channel and audio-level events through one dispatch table instead of per-event closures (the Nitro `stats` module replaces the per-SSRC JS loop of fact 9, docs/10-performance-playbook.md#3 C5) | Removes per-event closure dispatch and per-packet JS work | low | Checklist items 1 and 3: audio-level events fire per packet interval per stream; the JS path allocates a closure result per event. |

None of the section 2 or 4 techniques apply: this file holds no media bytes and no timers of its own. What breaks first at 10x scale: audio-level and byte-sent listeners per participant; the forwarder adds no cost per event beyond one emit.

## Tests and fixtures

No dedicated upstream spec exists for this class (no `JitsiConferenceEventManager.spec.ts` in the repo root listing; unverified). Behavior is covered indirectly by `JitsiConference.spec.ts`. For the corpus, the fixtures that exercise this wiring are the join-failure presence fixtures named in [JitsiConferenceErrors.md](JitsiConferenceErrors.md).

## Open questions

1. `EventEmitterForwarder` argument semantics when a constant is appended (forward with extra argument). Resolve by reading `modules/util/EventEmitterForwarder.ts` in a second pass. blocked: second pass over modules/util/EventEmitterForwarder.ts
