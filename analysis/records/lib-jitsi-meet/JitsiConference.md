---
id: lib-jitsi-meet:JitsiConference.ts
repo: lib-jitsi-meet
path: JitsiConference.ts
lang: ts
loc: 5451
kind: source
priority: 0
target: client
subsystem: client.conference
status: done
decision: adapt
risk: high
requirements: [R-cl-001, R-cl-002, R-cl-003]
touchpoints: ["conference@jitsi.org/protocol/focus", "jitsi-participant-metadata presence", "colibri websocket JSON", "jingle session-initiate"]
rust_crates: [nitro-modules]
perf_items: 2
tests_to_port: []
fixtures_needed: ["colibri2/", "muc/"]
links:
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceErrors.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEvents.ts]]"
  - "[[lib-jitsi-meet:JitsiParticipant.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/ScreenObtainer.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/AVModeration.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/BreakoutRooms.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/FileSharing.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/xmpp.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/Lobby.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/MediaSessionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/Polls.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/RoomMetadata.ts]]"
  - "[[lib-jitsi-meet:modules/e2ee/E2EEncryption.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/KeyHandler.js]]"
  - "[[lib-jitsi-meet:modules/e2ee/ManagedKeyHandler.js]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_audio_translation_component.lua]]"
  - "[[lib-jitsi-meet:modules/e2ee/OlmAdapter.js]]"
  - "[[docker-jitsi-meet:web/rootfs/defaults/system-config.js]]"
  - "[[lib-jitsi-meet:JitsiConference.spec.ts]]"
  - "[[lib-jitsi-meet:JitsiConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:modules/RTCStats/RTCStats.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts]]"
  - "[[lib-jitsi-meet:modules/detection/P2PDominantSpeakerDetection.ts]]"
  - "[[lib-jitsi-meet:modules/detection/VADAudioAnalyser.ts]]"
  - "[[lib-jitsi-meet:modules/e2eping/e2eping.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/AvgRTPStatsReporter.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStats.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/SpeakerStatsCollector.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/statistics.ts]]"
  - "[[lib-jitsi-meet:modules/version/ComponentsVersions.ts]]"
---
## Purpose

`JitsiConference` is the client conference core. It owns the participant roster, the two media sessions (JVB and P2P), the presence-driven signaling state, and the public `lib-jitsi-meet` API for join, leave, tracks, messages, moderation, and quality control. It is a coordinator: nearly every operation delegates to `ChatRoom`, `JingleSessionPC`, `RTC`, or `QualityController` (lib-jitsi-meet:JitsiConference.ts:296-603).

This is a behavior reference, not a port target (analysis/ANCHOR.md; docs/05-client-integration-rn.md#4 option D). Our apps keep the stock client stack. Deep material lives in [JitsiConference-notes.md](JitsiConference-notes.md).

## In the system

`JitsiConnection.createConference` is the only constructor caller (lib-jitsi-meet:JitsiConnection.ts:177). The constructor builds the `JitsiConferenceEventManager` (JitsiConference.ts:435) and `_init` builds the `ChatRoom`, `RTC`, `QualityController`, `Statistics`, and detection modules (JitsiConference.ts:644-852). Incoming protocol callbacks come from two directions: `JitsiConferenceEventManager` forwards RTC and XMPP events (dominant speaker, ICE states, bridge channel), and the XMPP layer calls the `on*` methods directly (`onIncomingCall` at JitsiConference.ts:4314, `onMemberJoined` at :3942, `onCallEnded` at :4345). Invariants: exactly one MUC room per conference name per connection (JitsiConference.ts:425-432); the MUC nickname equals the colibri endpoint id and is 8 hex digits (JitsiConference.ts:610-637); at most one active media session carries media at a time (`p2p` flag, JitsiConference.ts:1254-1297).

## Behavior notes

1. The endpoint id is the MUC nickname resource. Authenticated users get a random 8-hex id; anonymous users reuse the first 8 hex characters of their node or get a random id (JitsiConference.ts:616-637).
2. Join arms a 5 s analytics timer for a missing JVB `session-initiate` when two or more participants are present (JitsiConference.ts:208, 1168-1183).
3. Incoming JVB offers are rejected with Jingle `security-error` unless the remote MUC jid is the focus (JitsiConference.ts:4318-4331).
4. `_setBridgeChannel` prefers the SCTP data channel when the offer has `content[name="data"]` and `preferSctp` is not disabled; otherwise it picks the `web-socket` url, honoring `ignoreDomain` (JitsiConference.ts:1734-1773). Docs/03-control-plane.md#3 step 13 describes the server side.
5. Local mute and video type are written to presence through `SignalingLayerImpl` by source name, and one presence stanza is sent per Jingle pass via a `ctx.skip` flag (JitsiConference.ts:1572-1604, 2714-2723).
6. Conference properties arrive from jicofo presence: `audio-limit-reached`, `video-limit-reached`, `bridge-count`, `visitor-codecs`, `visitor-count`; property changes drive unmute-permission events and re-evaluate P2P (JitsiConference.ts:2236-2294).
7. Dominant speaker transitions are deduplicated in `JitsiConferenceEventManager` against `lastDominantSpeaker` and `dominantSpeakerIsSilent` (JitsiConference.ts:369, 402; JitsiConferenceEventManager.ts:543-553).
8. Receiver control delegates to `QualityController`: `setLastN` (JitsiConference.ts:3698-3719), `setReceiverConstraints` (JitsiConference.ts:4955-4957), `setReceiverVideoConstraint`, `setSenderVideoConstraint`, `setAssumedBandwidthBps` (JitsiConference.ts:4965-4990).
9. `_sendBridgeVideoTypeMessage` maps muted or absent tracks to `none` and high-fps desktop to `desktop-high-fps`, sent on the bridge channel (JitsiConference.ts:2585-2593).
10. P2P requires exactly one peer with no bot, no visitors, no transcription, and no active translation; the lexicographically smaller endpoint id initiates; start after a leave is deferred by `backToP2PDelay` (default 5 s) (JitsiConference.ts:517-525, 1409-1428, 1452-1465).
11. P2P fallback latches off for the call on ICE failure, on SSRC regeneration (`source-remove` on the P2P session), and after two samples of a TCP-relayed P2P path when the JVB path is cheaper (JitsiConference.ts:1858-1896, 1967-1971, 2029-2046).
12. JVB ICE failure retries in place up to `MAX_CONNECTION_RETRIES` with 1 s jittered backoff; no recovery within 15 s falls back to the terminate-and-reinvite path; exhausted retries fire `CONFERENCE_FAILED` with `ICE_FAILED` (JitsiConference.ts:214, 1952-2026).
13. `addTrack` allows one audio track and one video track per video type unless `testing.allowMultipleTracks`; the first track goes through `replaceTrack(null, track)` for a single offer/answer cycle (JitsiConference.ts:3447-3504, 3539-3600).
14. `onMemberLeft` drops the participant's SSRCs and renegotiates unless the `ssrc-rewriting` feature flag is on; under rewriting the track keeps its slot with a null source name and owner (JitsiConference.ts:4030-4051).
15. Audio translation requests are delta-only, correlated by stanza id with a 15 s expiry, subscribed by the `{endpointId}-a0.{language}` source-name convention, and disable P2P while active (JitsiConference.ts:201, 2358-2383, 2534-2541, 3836-3838).
16. `leave()` closes the bridge channel and both Jingle sessions, removes listeners, then awaits `room.leave()`; on error it still removes all participants locally (JitsiConference.ts:2993-3112).
17. `sendMessage` sends objects over the bridge channel when `sendThroughVideobridge` is set, otherwise over MUC as `body` or `json-message` (JitsiConference.ts:4767-4813).

## Rust design

No port. This file defines the client behavior contract that our Rust servers must satisfy (docs/05-client-integration-rn.md). The workstream consumes it three ways:

1. Test oracle semantics. Server conformance tests (docs/06-topology.md matrix) replay this state machine: join timer at fact 2, focus-only JVB offers at fact 3, presence property names at facts 5-6, and leave ordering at fact 16.
2. Nitro boundary. Per docs/05-client-integration-rn.md#5.4 [R-cl-003], protocol logic (this file) stays TypeScript. A Nitro `colibri-channel` module (fact 9, fact 8 JSON) and `xmpp-core` module move bytes only (docs/10-performance-playbook.md#3 C1, C2).
3. Rust mirror for our own tooling. If the client workstream later builds a Rust headless client for testing, mirror these structures: `Conference { participants: HashMap<EndpointId, Participant>, jvb: Option<JingleSession>, p2p: Option<JingleSession>, p2p_active: bool, p2p_latched: bool, properties: ConferenceProperties }` with the P2P rules of facts 10-11 and the ICE ladder of fact 12.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Coalesce local presence updates: one dirty flag plus a microtask debounce across `_fireMuteChangeEvent`, `_setNewVideoType`, and property sets (each path sends its own presence stanza today, JitsiConference.ts:1037, 1603, 4621-4648) | Fewer presence stanzas per mute/replace burst on large rooms | medium | Checklist item 3: each stanza is a full XMPP round trip through the server fan-out; changes are observable on the wire, so the stock server must tolerate a small delay. Keep for the Nitro-era client only. |
| Replace `getParticipants()` array allocation in per-audio-level event paths (JitsiConference.ts:3724-3726, called from `_buildDesiredTranslations` and count checks on every member change) | Removes per-event array churn on the JS thread | low | Checklist item 1: allocation per event is pure waste at 100+ participants; invisible to the wire. |

None of the section 2 packet-path techniques apply: this file never touches media bytes. What breaks first at 10x scale: presence fan-out on join storms (every client sends several presences at join) and the deep `isEqual` on properties (JitsiConference.ts:2237) is negligible.

## Tests and fixtures

Upstream reference tests (behavior reference, not ported): `JitsiConference.spec.ts` covers track rules and P2P decisions (lib-jitsi-meet:JitsiConference.spec.ts, unverified coverage detail). The server-side conformance fixtures that gate our crates are: a MUC presence sequence with `jitsi_participant_*` and `SourceInfo` children; a JVB `session-initiate` with `bridge-session` region and a `content[name="data"]`; a bridge offer with `web-socket` transport; and a `CONFERENCE_PROPERTIES_CHANGED` presence payload. These belong to the focus and bridge fixture sets (`colibri2/`, muc fixtures), not to a client fixture directory. — blocker: needs the referenced upstream source (not under reference/)

## Open questions

1. Exact `startAudioMuted`/`startVideoMuted` application when the media session already exists: the client ignores the policy in that case (JitsiConference.ts:3989-3995). Confirm focus-side enforcement to know whether the server must also apply it. Resolve with the jicofo `ConferenceIqHandler` record. resolved: see analysis/records/jicofo/jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.md (corpus complete)
2. `getShortTermCredentials` (JitsiConference.ts:5428-5434) relies on `room.getShortTermCredentials`; the XEP-0215 flow lives in `ChatRoom`/`moderator.js`. Resolve with a second pass on `modules/xmpp/`. resolved: see analysis/records/lib-jitsi-meet/modules/xmpp/moderator.md (corpus complete)
