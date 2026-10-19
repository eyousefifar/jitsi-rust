# JitsiMeetConferenceImpl — port notes

Companion to [JitsiMeetConferenceImpl.md](JitsiMeetConferenceImpl.md). Deeper state-machine detail a Rust port needs. All line cites refer to `jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java` unless another file is named.

## 1. Lifecycle timeline

1. **Construct** (319-367): config from request properties; etherpad name; translation manager wired to `conferenceSources`; conference-start timeout armed immediately (354). No XMPP traffic yet.
2. **start()** (427-477): CAS on `started`; registers `BridgeSelectorEventHandler`; joins the room if the client connection is registered; creates `JibriRecorder` and `JibriSipGateway` when their detectors are non-null. Any exception → `stop()` → rethrow. `FocusManager.conferenceRequest` only calls `start()` on the creator path (FocusManager.kt:108-111).
3. **joinTheRoom** (606-666): create `ChatRoom`, `join()`, then in order: `setMeetingId` (570-600; MUC-config value wins, else random UUID; listener enforces global uniqueness, duplicate → RuntimeException), `maybeInitColibriForTranscription` (2686-2700), record `mainRoomJid` (breakout marker), install role manager (see §4), build presence (etherpad + component versions + `supports-session-restart` property + `visitors-enabled` when configured + conference properties + externally set extensions).
4. **Steady state**: events from ChatRoom listeners (§2), colibri manager (§3), bridge selector (§3), participant IQ entry points.
5. **stop()** (483-553): idempotent via CAS. Order: visitor stats stop → jibri SIP gateway shutdown → recorder shutdown → selector handler removed → colibri listener removed → `expireBridgeSessions()` (1075-1085) → `leaveTheRoom()` (757-819; disconnect-vnode IQs fire first, then visitor rooms leave, then the main room leaves, all on the IO pool) → metrics → `listener.conferenceEnded`. `FocusManager.conferenceEnded` then deregisters the room, frees the meeting ID, and notifies breakout main rooms (FocusManager.kt:154-181).

### Timeout inventory

| Timer | Armed when | Fires | Cancelled | Lines |
|---|---|---|---|---|
| conference-start | construction; re-armed on repeat conference IQ or breakout-switch leave | `stop()` unless breakout rooms exist | first member join | 354, 846, 1148-1154, 2462-2517 |
| single-participant | member leaves exactly 1 participant | terminate that participant (`EXPIRED`, session-terminate yes, source-remove no) + expire bridge sessions, unless connects exist | any member join; connects appearing | 888, 1122-1125, 2442-2460, 2796-2834, 3123-3139 |
| reconnect | XMPP disconnect with SM enabled | `stop()` after client reply timeout | successful re-registration | 1216-1262 |

## 2. Chat-room event handling

- `memberJoined` (main room, 2991-3015): hop to IO pool with an OTel span; `onMemberJoined` (825-900) yields once if the caps cache lacks the JID (831-838, race with Smack's async caps listener), discovers features before taking `participantLock`, re-verifies room membership under the lock, drops `MemberRole.VISITOR` when visitors are disabled, gates on `checkMinParticipants`, cancels the single-participant timeout, then invites all members (first participant) or only the newcomer.
- `memberKicked`/`memberLeft` (3017-3044): direct call into `onMemberKicked`/`onMemberLeft` (1087-1133). Never send `source-remove` on MUC leave — other clients infer removal from MUC presence (1106-1107).
- `localRoleChanged` (3047-3055): anything other than OWNER stops the conference. The focus cannot function without owner privileges.
- `startMutedChanged` (2984-2988): copies AV-moderation start-muted flags into join-time state.
- `numAudioSendersChanged`/`numVideoSendersChanged` (3062-3072 → 731-752): publish `audio-limit-reached`/`video-limit-reached` presence properties only on state transitions.
- `transcribingEnabledChanged` (3074-3078 → 2638-2678): see §5.
- `audioTranslationRequestsChanged` (3086-3100): merges per-room translator headers over static config and pushes the request set into `ConferenceTranslationManager` (speech-to-speech translation; distinct from text translation).
- Visitor-room events (2886-2955): only `MemberRole.VISITOR` members are processed; `memberJoined` hops to the IO pool; `roomDestroyed` maps the room back to its node and discards it (2243-2280: terminate visitors, leave, `DisconnectVnode`).

## 3. Participant ↔ bridge allocation coordination

### Invite pipeline

`inviteChatMember` (927-975) → `Participant` created with discovered features, metrics, visitor-codec aggregation → `inviteParticipant` (984-999) → `ParticipantInviteRunnable` on the IO pool (see [ParticipantInviteRunnable.java] record for the offer/allocate/jingle sequence). The conference computes start-muted flags at launch time (1011-1045): forced flags win; otherwise muted iff `participantCount > min(maxSenders, configStartMuted)`.

### Failure and recovery paths

- Invite failure (`onInviteFailed`, 2347-2356): terminate with `GENERAL_ERROR`, session-terminate yes, source-remove yes.
- Client `iceFailed` (1294-1317): only honored when the bridge-session ID matches the current Colibri session; marks the bridge (`endpointRequestedRestart`, feeds selection penalty) and re-invites.
- Client in-place `iceRestart` (1330-1346): session-ID validated, forwarded to Colibri; deliberately does NOT mark the bridge (network change, not bridge failure).
- Bridge declines the restart (`endpointIceRestartFailed`, 3224-3237): full re-invite, still no bridge penalty.
- Bridge loss (selector events 2836-2881; colibri `bridgeRemoved` 3170-3176): Colibri `removeBridge` returns the orphaned endpoint IDs; all are re-invited (`participantsMoved` metric).
- Endpoint removed by the bridge itself (3179-3183): re-invite with `updateParticipant=false` (no colibri update needed, the endpoint is being recreated).
- Re-invite mechanics (2417-2437): with `ReinviteMethod.RestartJingle`, remove sources (send source-remove), terminate Jingle, then invite as fresh; otherwise `transport-replace` keeps the Jingle session.

### Source propagation invariants

All source mutations go through `ValidatingConferenceSourceMap` (tryToAdd/tryToRemove/remove) with per-user SSRC and group limits (267-270). Every accepted mutation: (1) update Colibri `updateParticipant` with the participant's full current source set, (2) fan out `source-add`/`source-remove` to all other participants, (3) `translationManager.reapply` (synthetic translation sources depend on real sources existing). `acceptSession` additionally flushes the participant's queued remote sources once the Jingle session is ready (1563-1565).

## 4. Owner and role handling

Selection at join (622-634):
- `AuthenticationRoleManager` when `authenticationAuthority != null` (authenticated-owner mode; docs/03-control-plane.md R-fc-007).
- Else `AutoOwnerRoleManager` when `ConferenceConfig.enableAutoOwner()` and the room is NOT a breakout room (`mainRoomJid == null`).
- Else none (breakout rooms rely on the prosody breakout module).

Both get installed as chat-room listeners and receive an immediate `grantOwnership()` call. Auto-owner is a state machine in [[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]: the first participant meeting the criteria is promoted to owner; on its leave the next candidate is promoted. The conference itself must stay owner: `localRoleChanged` to a non-owner role stops everything (3047-3055).

## 5. Mute / AV-moderation state machine

Two enforcement layers sync through `ChatRoom.isMemberAllowedToUnmute(jid, mediaType)` (the AV-moderation whitelist, maintained from `avmoderation` component messages by [[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]):

1. **Per-moderator mute** (`handleMuteRequest`, 1670-1739):
   - mute self: allowed; mute other: requires moderator rights.
   - unmute self: allowed only if whitelisted for that media type or moderator; unmute other: always rejected.
   - `shouldSuppressForceMute` ([[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]:343): jigasi without audio-mute support, jibri — never force-muted.
   - Colibri force-mute value = NOT whitelisted: audio maps to AUDIO; video or desktop non-whitelisted maps to VIDEO (covers screen share).
2. **Global AV-moderation change** (`muteAllParticipants`, 1852-1921): recompute for every participant (except the actor and suppressed ones) and push both mute AND unmute sets to Colibri, then send each participant a mute IQ so clients update their UI.

Join-time enforcement: `startAudioMuted`/`startVideoMuted` flags (set by `startMutedChanged`, i.e. `startMutedMetadata`) plus sender-count limits decide the invite's start-muted extensions (1011-1045).

## 6. Visitors model

- Redirection decision (`redirectVisitor`, 2002-2066): redirect iff (visitors already in use) OR (client asked `visitor=true`) OR (participant count >= soft limit). Never redirect when: lobby enabled (mutually exclusive with visitors), room disabled visitors, `requireMucConfigFlag` unsatisfied, breakout room. jibri/transcriber members never count toward the limit (2072-2084).
- Node rooms (`selectVisitorNode`, 2092-2213): one `ChatRoom` per visitor node, keyed by node ID; failure to join removes the room so the node stops receiving visitors; broadcast to visitors requires `ConnectVnode` once `visitorsBroadcastEnabled`.
- Node loss (`visitorConnectionReset`/`roomDestroyed`, 2216-2280): terminate the room's visitors as if they left, leave the room, `DisconnectVnode`.
- Visitor stats: `RateLimitedStat` publishes `visitor-count` presence property at a throttled interval (158-164); `PreferenceAggregator` publishes the intersection of visitor codecs as `visitor-codecs` (356-364) — used to constrain offers in large meetings.

## 7. Transcription and translation wiring

- `enableTranscription` (volatile; room-metadata thread vs join thread, 257-262) gates a transcriber connect on the bridge.
- Colibri manager creation is lazy and requires `meetingId` (393-416). All transcription/translation state received before creation is replayed on creation (`applyTranscriptionState`, `translationManager.reapply`, 409-413).
- Enabling transcription lowers `minParticipants` to 1 while connects exist (1060-1063) and, if members are already present but uninvited, starts their sessions immediately (2672-2676).
- Text translation (transcript languages) is signaled per transcriber connect via `setTextTranslationLanguages` (2752-2767); speech-to-speech translation runs in `ConferenceTranslationManager` with synthetic sources layered onto `conferenceSources`.

## 8. Conference presence properties

`setConferenceProperty` (674-703) stores into a concurrent map and, on change, pushes a fresh `ConferenceProperties` extension to the main room and every visitor room. Keys written here: `supports-session-restart` (647-650), `visitors-enabled` (652-659), `visitor-count` (160-163), `visitor-codecs` (359-362), `audio-limit-reached`/`video-limit-reached` (737, 750), `bridge-count` (3112-3115), `audio-recording-enabled` (2647). External callers add whole extensions via `setPresenceExtension` (705-719), keyed by QName so later sets replace earlier ones.

## 9. Rust port mapping summary

- One actor task per conference; typed inbox messages: `ChatRoomEvent`, `BridgeSelectorEvent`, `ColibriManagerEvent`, `ConferenceCommand` (mute, terminate, move, redirect, jibri), `TimeoutFired`.
- Internal tables: participants by occupant JID and by endpoint ID; visitor rooms by node; properties map; `ValidatingConferenceSourceMap`; pending invite tasks (abort handles replace `Participant.setInviteRunnable` cancellation).
- All fan-out loops (`propagateNewSources`, `sendSourceRemove`, `muteAllParticipants`) become bounded per-participant sends; keep the upstream suppression rules exactly (no source-remove on leave, suppressed participants skipped).
- OTel spans around member-joined/member-left/room-destroyed/conference IQ (upstream 2963-2980, 2996-3014, ConferenceIqHandler) become `tracing` instrument spans.
