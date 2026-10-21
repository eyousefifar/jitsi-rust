# JitsiConference-notes — deep state machines

Sidecar for [lib-jitsi-meet:JitsiConference.ts](JitsiConference.md). All citations are `lib-jitsi-meet:JitsiConference.ts` unless noted.

## 1. Join flow (client side of docs/03 section 3)

The client join sequence maps to docs/03-control-plane.md#3 steps 1 to 13.

1. Construction. `JitsiConnection.createConference` is the only constructor caller (JitsiConnection.ts:177). The constructor rejects uppercase room names (JitsiConference.ts:410-420) and rejects a second room with the same name on one connection (JitsiConference.ts:425-432).
2. Endpoint id. `resourceCreator` makes the MUC nickname, and the nickname is the colibri endpoint id. It must be 8 lowercase hex digits, because "in some cases they get serialized into a 32bit field" (JitsiConference.ts:610-637). Authenticated users always get a random id (JitsiConference.ts:619-622).
3. `_init` builds the room and the modules. `createRoom` on the XMPP plugin (JitsiConference.ts:650-656). The `SignalingLayerImpl` gets the room reference (JitsiConference.ts:658). RTC, QualityController, Statistics, ConnectionQuality, AvgRTPStatsReporter, SpeakerStatsCollector, P2PDominantSpeakerDetection are all built here or in the constructor (JitsiConference.ts:489-505, 713-747, 831).
4. MUC join. `join()` calls `room.join(password, replaceParticipant)` and then arms the session-initiate timeout (JitsiConference.ts:2834-2838). The timeout fires an analytics event when two or more participants exist and no JVB Jingle session arrived within 5 s (JitsiConference.ts:208, 1168-1183).
5. Conference IQ. The conference request goes through `room.xmpp.moderator` (`moderator.js`), not this file. `authenticateAndUpgradeRole` opens a second XMPP connection, runs `moderator.authenticate`, then re-sends the conference request with `sendConferenceRequest` and resets `conferenceRequestSent` (JitsiConference.ts:2852-2954). Wire shape: `<conference xmlns='http://jitsi.org/protocol/focus'>`, docs/04-protocol-reference.md row at line 44.
6. JVB offer. `onIncomingCall` rejects non-focus initiators with Jingle `security-error` (JitsiConference.ts:4318-4331). `isFocus` is a ChatRoom check on the MUC jid (JitsiConference.ts:4725-4727). `_acceptJvbIncomingCall` reads the `bridge-session` region attribute from the offer and emits `SERVER_REGION_CHANGED` (JitsiConference.ts:1648-1651), initializes the `JingleSessionPC` with codec settings (JitsiConference.ts:1662-1674), picks the bridge channel (JitsiConference.ts:1682), and calls `acceptOffer` with the local tracks (JitsiConference.ts:1687-1712).
7. Bridge channel choice. `_setBridgeChannel` prefers SCTP when the offer has a `content[name="data"]` and `preferSctp` is true (default true, JitsiConference.ts:1736-1740). Otherwise it takes the first `transport>web-socket` url, skipping hosts named by `bridgeChannel.ignoreDomain`, with a fallback to the first url when all were skipped (JitsiConference.ts:1742-1762). When neither exists it logs a warning and runs with no bridge channel (JitsiConference.ts:1770-1772). This is the client half of the colibri WebSocket advertisement described in docs/03-control-plane.md#3 step 13.
8. Leave. `leave()` teardown order: dispose stats reporter and e2eping, remove local tracks from the pc, close the bridge channel, send left analytics, dispose statistics, cancel delayed ICE handling, clear the SI timeout, close both Jingle sessions, remove room listeners and connection-scoped Strophe handlers, detach the signaling layer, then `room.leave()` (JitsiConference.ts:2993-3112). When `room.leave` rejects, the client removes every participant locally so the UI does not keep ghosts (JitsiConference.ts:3093-3099). `dispose()` chains a connection disconnect (JitsiConference.ts:3119-3122).

## 2. Presence and the signaling layers

The client keeps three synchronized views of remote state:

1. MUC presence (`ChatRoom.presMap`), the source of truth from the server.
2. `SignalingLayerImpl` source state: per-endpoint, per-source mute and video type, plus the SSRC-to-owner map (modules/xmpp/SignalingLayerImpl.ts:34-43).
3. `JitsiConference.participants`: a `Map<endpointId, JitsiParticipant>` (JitsiConference.ts:441).

Local state changes follow one pattern: update the presence map through the signaling layer, then send presence. `_setTrackMuteStatus` writes mute state by source name (JitsiConference.ts:2714-2723). `_setNewVideoType` writes video type by source name (JitsiConference.ts:1140-1148). `_updateRoomPresence` applies both for every local track on a Jingle pass and sends at most one presence per pass using a `ctx.skip` flag (JitsiConference.ts:1572-1604). Presence is re-sent after `SESSION_ACCEPT`, `SOURCE_ADD`, and `SOURCE_REMOVE` (JitsiConference.ts:695-698).

Participant properties use the `jitsi_participant_<name>` presence convention; `setLocalParticipantProperty` maps to `sendCommand` (JitsiConference.ts:4621-4623). Codec preference lists and the transcription language ride presence this way at join time (JitsiConference.ts:840-851).

Conference-level properties come from jicofo presence through `CONFERENCE_PROPERTIES_CHANGED`. `_updateProperties` diffs with a deep `isEqual`, emits `PROPERTIES_CHANGED`, derives the audio and video unmute-permission flags, feeds `bridge-count` into analytics, parses `visitor-codecs`, and re-evaluates P2P when `visitor-count` changes (JitsiConference.ts:2236-2294).

Member lifecycle. `onMemberJoined` ignores the resource `focus` and the local user, builds a `JitsiParticipant`, attaches remote tracks when source signaling arrived before presence, emits `USER_JOINED`, applies the translation delta, re-evaluates P2P, and applies the `startAudioMuted`/`startVideoMuted` count policy (JitsiConference.ts:3942-4012). `onMemberLeft` updates SSRC owners on every media session, renegotiates to drop SSRCs unless the `ssrc-rewriting` feature flag is on, removes tracks and the participant, and triggers deferred P2P start (JitsiConference.ts:4020-4072). Kicks: a self-kick leaves and disconnects; a remote kick emits `PARTICIPANT_KICKED` (JitsiConference.ts:4089-4116).

## 3. Dominance

Dominant speaker state on this file is two fields: `lastDominantSpeaker` and `dominantSpeakerIsSilent` (JitsiConference.ts:369, 402). The actual transition lives in `JitsiConferenceEventManager`, which listens on `RTCEvents.DOMINANT_SPEAKER_CHANGED`, deduplicates by comparing both fields, and re-emits the conference event (JitsiConferenceEventManager.ts:543-553). P2P mode has its own detector, `P2PDominantSpeakerDetection`, created unconditionally at init (JitsiConference.ts:830-831). The Rust/Nitro client port must keep the deduplication and the silence flag, because the UI treats a repeated dominant-speaker event as noise.

## 4. Receivers (what the client asks the bridge to forward)

The receiver-side API on this file is a thin delegation to `QualityController`:

- `setLastN` validates an integer greater than or equal to -1 and forwards to `receiveVideoController.setLastN`; in P2P it also toggles the P2P video transfer active flag (JitsiConference.ts:3698-3719). `channelLastN` from config is applied during `_init` (JitsiConference.ts:826-828).
- `setReceiverConstraints` forwards the receiver video constraints message (`lastN`, `selectedSources`, `onStageSources`, `defaultConstraints`, per-source `constraints`) to `ReceiveVideoController` (JitsiConference.ts:4937-4957). This is the JSON the client sends on the bridge channel; wire shape in docs/04-protocol-reference.md section on the colibri channel.
- `setReceiverVideoConstraint`, `setSenderVideoConstraint`, `setAssumedBandwidthBps` delegate the same way (JitsiConference.ts:4965-4990).
- `getForwardedSources` reads the forwarded source list from RTC (JitsiConference.ts:3673-3675).
- Audio subscription: `setAudioSubscriptionMode` normalizes the legacy `{mode,list}` message and forwards to the audio controller (JitsiConference.ts:3685-3688). The subscription is re-sent on every data channel open when audio translation is on (JitsiConference.ts:861-872).

Local video type signaling to the bridge: `_sendBridgeVideoTypeMessage` maps a muted or missing track to `none`, and a desktop track above the default frame rate to `desktop-high-fps` (JitsiConference.ts:2585-2593). It fires on data channel open, on mute changes when the browser does not mute by stream removal, and on track add or replace (JitsiConference.ts:861-866, 1026-1035, 3483, 3583-3586). React Native mutes the camera by `track.enabled`, so desktop tracks use remove-as-mute there (JitsiConference.ts:1028-1031).

## 5. P2P state machine

States: `p2p` (media active), `p2pJingleSession`, `_p2pFallbackLatched`, `deferredStartP2PTask` (JitsiConference.ts:384-410, 515-553).

1. Eligibility. `_shouldBeInP2PMode` requires: not latched, exactly one peer, no poltergeist or Jigasi peer, no visitors, no transcribing, and no active audio translation (JitsiConference.ts:1452-1465). `_maybeStartOrStopP2P` additionally requires the config switch, no test mode, Firefox at 109 or later with the flag, and E2EE off (JitsiConference.ts:1375-1383, 595-596).
2. Initiator election. The peer with the lexicographically smaller endpoint id initiates; equal ids abort (JitsiConference.ts:1409-1417).
3. Deferred start. After a participant leaves, start is delayed by `backToP2PDelay` (default 5 s) to survive page reloads (JitsiConference.ts:517-525, 1419-1428).
4. Switch. `_setP2PStatus(true)` fires on ICE established: it removes remote JVB tracks, adds remote P2P tracks, and suspends JVB media transfer with `setMediaTransferActive(false)` (JitsiConference.ts:2156-2226, 1236-1245). The reverse happens in `_stopP2PSession` (JitsiConference.ts:1480-1564).
5. Fallback triggers: P2P ICE failed or interrupted (JitsiConference.ts:1929-1971, 1933-1938), SSRC regeneration detected as source-remove (`P2P_TERMINATION_REQUIRED`, JitsiConference.ts:2029-2046), a TCP-relayed P2P path while the JVB has a cheaper one, sampled twice (JitsiConference.ts:1858-1896, 221), and an incoming P2P offer when ineligible is declined with `decline` or `busy` (JitsiConference.ts:1814-1854). ICE failure and the TCP-relay fallback latch P2P off for the rest of the call (JitsiConference.ts:1499-1501, 1967-1971).

## 6. JVB ICE recovery

On JVB ICE failure the client retries in place up to `MAX_CONNECTION_RETRIES` with a jittered backoff starting at 1 s (JitsiConference.ts:1972-1986, 474). `restartJvbIce` sends the restart request through the Jingle session; Jicofo answers by re-signaling the transport over `transport-info` while the old ICE agent still carries media (JitsiConference.ts:2553-2575). If ICE does not reach connected or completed within 15 s, or the request fails, the client falls back to `IceFailedHandling`, the legacy terminate-and-reinvite path (JitsiConference.ts:214, 2008-2026). Exhausting retries emits `CONFERENCE_FAILED` with `ICE_FAILED` (JitsiConference.ts:1987-1997).

## 7. Track add and replace contract

`addTrack` allows one audio track and one video track per video type; a second camera stream is rejected unless `testing.allowMultipleTracks` (JitsiConference.ts:3452-3492). The first track goes through `replaceTrack(null, track)`, which is one offer/answer cycle across both media sessions (JitsiConference.ts:1053-1069, 3539-3600). Presence is sent early for desktop tracks so remote clients create the tile before the Jingle signaling arrives (JitsiConference.ts:3496-3503). `replaceTrack` rejects mixing video types and disposed tracks, and reuses the old source name for the new track (JitsiConference.ts:3544-3559).

## 8. Audio translation (new in this tree)

State: default receiver language, per-participant overrides, the last advertised request map, and pending requests keyed by stanza id with a 15 s expiry (JitsiConference.ts:201, 314-347, 2408). Requests are delta-only against the advertised state, and the advertised state commits only after a successful send (JitsiConference.ts:2358-2383). Translated sources are subscribed by the naming convention `{endpointId}-a0.{language}` on top of the `all` baseline (JitsiConference.ts:2526-2541). The component replies only on failure, so errors are correlated by stanza id (JitsiConference.ts:2445-2467). Active translation disables P2P (JitsiConference.ts:3836-3838).

## 9. What a wire-compatible server must see

A server-facing summary (docs/05-client-integration-rn.md#6 rows exercised by this file):

- MUC presence carries: nick, mute states, video type, `jitsi_participant_*` properties, codec lists, region, transcription language, `SourceInfo`.
- Jingle with the focus: `session-initiate` accept, `source-add`/`source-remove` (with `SOURCE_ADD_ERROR` -> `TRACK_UNMUTE_REJECTED`, JitsiConference.ts:1080-1102), `transport-info` ICE restarts, `session-terminate` with Jingle reasons.
- Bridge channel JSON: `VideoTypeMessage`, receiver constraints, audio subscription, lastN-driven P2P video toggles.
- Conference IQ: sent by `moderator.js`; this file only re-triggers it in `authenticateAndUpgradeRole`.
