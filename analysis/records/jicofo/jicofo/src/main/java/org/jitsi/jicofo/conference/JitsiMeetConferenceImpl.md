---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java
lang: java
loc: 3255
kind: source
priority: 0
target: focus
subsystem: control.conference
status: done
decision: port
risk: high
requirements: [R-fc-001, R-fc-002, R-fc-004, R-fc-005, R-fc-007, R-fc-008]
touchpoints: ["Jingle (XEP-0166)", "RTP over Jingle (XEP-0167)", "conference-modify@jitsi:colibri2"]
rust_crates: [tokio, tracing, serde_json, metrics]
perf_items: 3
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceVisitorsTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt"
fixtures_needed: ["colibri2/", "jingle/", "muc-presence/"]
links:
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/XmppProvider.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoom.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomRoleManager.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ValidatingConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/translation/ConferenceTranslationManager.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranscriptionConfig.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/TranslationConfig.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/util/TracingUtil.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/version/CurrentVersionImpl.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/Reason.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeNotAvailablePacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ComponentVersionsExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/ConferenceProperties.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/EtherpadPacketExt.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionLanguageExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionRequestExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranscriptionStatusExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/TranslationLanguageExtension.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConference.java]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/MuteResult.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ClientRequirementsHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceMetrics.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/JitsiMeetConfig.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/jibri/JibriSession.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomImpl.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomListener.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/BaseJibri.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriRecorder.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jibri/JibriSipGateway.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/ConnectVnodePacketExtension.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/visitors/DisconnectVnodePacketExtension.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorsManager.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/jigasi/JigasiDetector.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/JigasiIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/MuteIqHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/AvModerationHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/RoomMetadataHandler.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/xmpp/VisitorConnectionMonitor.kt]]"
  - "[[jitsi-meet:resources/prosody-plugins/mod_muc_lobby_rooms.lua]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/RateLimitedStat.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/PreferenceAggregator.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ReinviteMethod.kt]]"

---
## Purpose

The conference core of jicofo (docs/03-control-plane.md#2.1 row "Core"). One instance per MUC room. It owns the participant map, the Jingle invite pipeline, the Colibri2 session manager, conference presence properties, the owner role manager, mute/AV-moderation enforcement, visitors redirection, transcription/translation wiring, and all conference timeouts. Deeper state-machine detail lives in [JitsiMeetConferenceImpl-notes.md](JitsiMeetConferenceImpl-notes.md).

## In the system

Only `FocusManager.createConference` constructs it (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/FocusManager.kt:119-151); `FocusManager.conferenceRequest` starts it (FocusManager.kt:90-117). It listens to: the main `ChatRoom` and per-node visitor rooms ([jicofo:.../xmpp/muc/ChatRoom.kt]), the `BridgeSelector` ([jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/BridgeSelector.kt]), and the `ColibriSessionManager` ([jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]). Per-participant work is delegated to [jicofo:.../Participant.kt] and [jicofo:.../ParticipantInviteRunnable.java]. Source validation is owned by [jicofo:.../ValidatingConferenceSourceMap.kt]. Upstream documents its own concurrency debt: three locks (`participantLock`, `this`, `BridgeSession#octoParticipant`) (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:79-83).

## Behavior notes

### Lifecycle and timeouts

1. The constructor schedules the conference-start timeout; when it fires the conference stops, unless breakout rooms exist for this room (jicofo:.../JitsiMeetConferenceImpl.java:354, 2493-2517). The timeout is cancelled on the first member join and re-scheduled by `FocusManager` on repeat requests (lines 846, 2462-2488; FocusManager.kt:106).
2. `start()` is CAS-guarded; it joins the room if the client connection is registered and creates `JibriRecorder`/`JibriSipGateway` when detectors exist. On failure it calls `stop()` then rethrows (lines 427-477).
3. `stop()` shuts down jibri/SIP gateways, unregisters listeners, expires all Colibri sessions, leaves the room asynchronously (visitor nodes disconnect first), then notifies `FocusManager.conferenceEnded` (lines 483-553).
4. `joinTheRoom` sets the meeting ID from the room config (random UUID fallback, uniqueness enforced via the listener's `meetingIdSet`), installs the role manager, and publishes presence: etherpad extension, component versions, and conference properties (lines 606-666; FocusManager.kt:183-194).
5. XMPP registration changes: reconnect without stream resumption stops the conference; disconnect with stream management schedules `stop` after the client reply timeout; otherwise stop is immediate (lines 1216-1262).
6. When exactly one participant remains, a single-participant timeout terminates it (`Reason.EXPIRED`) and expires the bridge sessions — unless Colibri connects exist (media export keeps the session alive) (lines 2442-2460, 2796-2834).
7. `maybeStop` stops when the main room is empty, unless breakout rooms exist or the last member left with MUC status `switch_room` (breakout switching) (lines 96, 1139-1161).

### Participants and allocation coordination

8. Member-join handling runs on the IO pool (feature discovery may block on disco#info). Under `participantLock` it re-checks membership, drops visitors when visitors are disabled, gates on `checkMinParticipants`, then invites all members (first participant) or just the new one (lines 825-918, 2991-3015).
9. `checkMinParticipants` counts main-room plus visitor-room members minus capability-rejected ones; active Colibri connects lower the minimum to 1 (lines 1050-1070).
10. Endpoints failing `clientRequirementsHandler.checkAndNotify` are never invited but stay in the MUC for chat-only use (lines 943-948).
11. `inviteParticipant` launches a `ParticipantInviteRunnable` on the IO pool with start-muted flags: forced `startAudioMuted`/`startVideoMuted` or participant count above `min(maxAudio/VideoSenders, config start-muted)` (lines 984-1045).
12. Member left: no `source-remove` is sent (the MUC presence change already informs others); with one participant left the single-participant timeout is armed; with none, bridge sessions expire (lines 1097-1133).
13. `terminateParticipant` terminates the Jingle session, removes sources, updates metrics and visitor codec aggregation under the lock, then removes the Colibri endpoint outside it (lines 1171-1209).
14. Source mutations validate through `ValidatingConferenceSourceMap`: `addSource` throws `SenderCountExceededException` when audio/video sender limits are hit, updates the bridge, propagates `source-add`, then reapplies translation state (lines 1442-1483). `removeSources` and `acceptSession` follow the same validate-update-propagate shape (lines 1490-1565).
15. Bridge events: a bridge shutting down, failing health checks, or being removed triggers Colibri `removeBridge` plus re-invite of its endpoint IDs (lines 2836-2881). A bridge coming up re-invites everyone only when the conference currently has zero bridges and meets the minimum (lines 2282-2303).
16. Colibri manager events update presence (`bridge-count`), re-evaluate the single-participant timeout on connect changes, toggle the `BridgeNotAvailablePacketExt` presence extension on selection failure/success, relay bridge ICE-restart transports to participants as `transport-info`, and convert a declined in-place ICE restart into a full re-invite (lines 3106-3238).
17. Client-triggered session control validates the bridge-session ID first: `iceFailed` re-invites and marks the bridge; `iceRestart` asks Colibri without penalizing the bridge; `terminateSession(reinvite=true)` removes sources and re-invites with `source-remove` (lines 1294-1346, 1357-1392).
18. Re-invite mode depends on `ReinviteMethod`: `RestartJingle` removes sources, terminates the Jingle session, and sends a fresh `session-initiate`; otherwise a `transport-replace` re-invite (lines 2417-2437).
19. Load-balancing API: `moveEndpoint`/`moveEndpoints` remove endpoints from a bridge and re-invite them elsewhere (lines 1956-1994).

### Roles, mute, and AV moderation

20. Role manager selection: `AuthenticationRoleManager` when an auth authority exists; otherwise `AutoOwnerRoleManager` when enabled and not a breakout room (lines 622-634; docs/03-control-plane.md#2.1 row "Roles"). Losing owner role stops the conference (lines 3047-3055).
21. `handleMuteRequest`: only moderators mute others; unmute is self-only and additionally requires the AV-moderation whitelist (`ChatRoom.isMemberAllowedToUnmute`) or moderator rights; jibri/jigasi without mute support suppress force-mute; the Colibri force-mute state is computed from the whitelist, with video covering both video and desktop (lines 1670-1739).
22. `muteAllParticipants` syncs Colibri force-mute with the whitelist in both directions (mute non-whitelisted, unmute whitelisted), skips the actor, then sends each participant a mute IQ (lines 1852-1921).
23. Chat-room sender counts drive `audio-limit-reached`/`video-limit-reached` presence properties; `startMutedChanged` updates join-time mute flags (lines 731-752, 2984-2988).

### Visitors, transcription, translation

24. `redirectVisitor` refuses redirection when the lobby is enabled, visitors disabled in the room, the config flag is required but missing, or the room is a breakout; it redirects when visitors are already in use, explicitly requested, or the soft participant limit is hit (lines 2002-2066).
25. `selectVisitorNode` joins a per-node visitor MUC with full failure cleanup, publishes the same presence, and signals the visitors component with `ConnectVnode` when broadcast is enabled (lines 2092-2213).
26. Transcription enable is idempotent, updates the `audio-recording-enabled` presence property, lazily creates the Colibri manager (meeting ID required), and starts sessions for waiting members; text-translation languages follow room metadata (lines 2638-2767, 3079-3082).
27. The Colibri session manager is created lazily on first allocation, after `meetingId` exists; pre-init transcription and translation state is replayed into it (lines 393-416, 409-413).

## Rust design

Replace the three-lock object with a single-owner tokio actor: `struct Conference` inside one task, all inputs as enum messages on an `mpsc` channel (chat-room events, bridge-selector events, colibri-manager events, IQ requests, timeout ticks). This removes the documented lock debt (fact above) while keeping the observable event order. Sub-state: `HashMap<OccupantJid, ParticipantHandle>`, `HashMap<EndpointId, OccupantJid>` (fixes the O(n) scans, see perf table), `ValidatingConferenceSourceMap`, conference properties map, visitor rooms map, timeout task handles.

Timeouts become `tokio::time::sleep` abort-handles stored in the actor (conference start, single participant, XMPP reconnect). Presence property updates become a broadcast to main and visitor rooms. Blocking disco#info discovery (fact 8) becomes an async lookup awaited before the invite decision. The caps `Thread.yield()` race workaround disappears with async feature discovery. Error taxonomy maps directly: `SenderCountExceeded`, `ValidationFailed`, `InvalidBridgeSessionId` as typed errors on the actor API. Metrics map to the `metrics` crate counters mirroring `ConferenceMetrics` and `IceRestartMetrics` (lines 3172, 3206-3221). Structure detail per state machine: see [JitsiMeetConferenceImpl-notes.md](JitsiMeetConferenceImpl-notes.md).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Index participants by endpoint ID; drop the linear scans in `reInviteParticipantsById` (list `contains` inside a participant loop, lines 2319-2337) and `endpointIceRestarted` (lines 3191-3201) | O(n*m) to O(n+m) per mass re-invite | low | Checklist item 5: at 10x scale (500 endpoints) a bridge failure triggers one re-invite per endpoint; quadratic scans show up first |
| Actor-owned state removes three locks and the IO-pool hop per member join (lines 825-899, 2991-3015) | Fewer wakeups and no lock contention during join storms | medium | Checklist item 3: per-message lock and channel ops move off the hot path; risk is event reordering, mitigated by one ordered actor inbox |
| Skip `getDebugState` JSON construction unless requested; build with `serde_json` only for rtcstats/debug pulls (lines 1758-1846) | Nothing on steady-state path | low | Checklist item 1: debug state walks all participants under the participant lock today |

Packet-path techniques S1-S8 do not apply (control plane only). S9 belongs to the XMPP crate. What breaks first at 10x: fan-out of `source-add`/`source-remove` to every participant on each join/leave (facts 14, 12); the port should keep the upstream trick of skipping `source-remove` on MUC leaves.

## Tests and fixtures

Port the four conference suites in `tests_to_port`; they cover invite/re-invite, visitors redirection, ICE restart relay, and the invite runnable against fakes. Fixtures: `colibri2/` (allocation and force-mute IQs), `jingle/` (`session-initiate` with `BridgeSessionPacketExtension` and `StartMutedPacketExtension`, `source-add`/`source-remove`), `muc-presence/` (focus presence with conference properties and `BridgeNotAvailablePacketExt`). Risk is high; these fixtures are the review gate.

## Open questions

1. Exact ordering guarantee between `memberLeft` and a concurrent colibri `endpointRemoved` re-invite for the same endpoint; upstream relies on the participant map as arbiter (lines 3179-3183). Resolve by tracing `ConferenceTest` scenarios in the M2 port. resolved: no explicit ordering guarantee upstream: the participant map is the arbiter (JitsiMeetConferenceImpl.java:3179-3183); the port reproduces the arbiter semantics and pins them with the ported ConferenceTest scenario
2. Whether visitor-room presence needs the full conference-properties refresh (upstream TODO, lines 2193-2194). Resolve against the visitors component record when written. resolved: the visitors component contract is analysis/records/jitsi-meet/resources/prosody-plugins/mod_visitors_component.md; the focus refresh stays the upstream TODO (JitsiMeetConferenceImpl.java:2193-2194) and the port keeps parity (TODO preserved)
