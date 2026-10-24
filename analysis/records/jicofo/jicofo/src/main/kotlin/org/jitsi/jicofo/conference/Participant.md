---
id: jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt
repo: jicofo
path: jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt
lang: kt
loc: 589
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: high
requirements: [R-fc-004, R-fc-008]
touchpoints: ["Jingle (XEP-0166)", "bridge-session", "ice-state", "initial-last-n@jitsi:colibri2"]
rust_crates: [tokio, tracing, metrics]
perf_items: 2
tests_to_port:
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ConferenceTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/IceRestartTest.kt"
  - "jicofo/src/test/kotlin/org/jitsi/jicofo/conference/source/SourceSignalingTest.kt"
fixtures_needed: ["jingle/", "muc-presence/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourceSignaling.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/SourcesToAddOrRemove.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleIqRequestHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleRequestHandler.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Features.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMember.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/ConferenceSourceMap.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/conference/source/EndpointSourceSet.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/OfferOptionsUtil.kt]]"
---
## Purpose

One per-conference-participant object (docs/03-control-plane.md#2.1 row "Core"). It binds one MUC occupant to its Colibri endpoint (`endpointId`) and its Jingle session, holds the per-endpoint feature capability queries, the delayed source-signaling state machine, the ICE-restart rate limiters, and the `JingleRequestHandler` that routes the participant's inbound Jingle IQs into the conference.

## In the system

Constructed only by `JitsiMeetConferenceImpl` member-join handling with the member's advertised features (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:943-957), then stored in the conference participant map and invited (963-973). It owns [jicofo:.../SourceSignaling.kt] and delegates all conference mutations to `JitsiMeetConferenceImpl` via the inner `JingleRequestHandlerImpl` (Participant.kt:381-588). The invite pipeline is [jicofo:.../ParticipantInviteRunnable.java], which calls `setInviteRunnable`/`inviteRunnableCompleted` (ParticipantInviteRunnable.java, see [jicofo:.../ParticipantInviteRunnable.java]). The Jingle session is [jicofo:.../JingleSession.kt], registered with `jingleIqRequestHandler` at creation (Participant.kt:369-374).

## Behavior notes

### Identity and capabilities

1. `endpointId` is the MUC occupant resource (`chatMember.name`); `mucJid` is the full occupant JID; `statId` comes from the member (jicofo:.../Participant.kt:82-83, 233-237).
2. Feature predicates come from the `Features` set captured at construction: SSRC rewriting, RTP mid demux (requires SSRC rewriting + `useRtpMidDemux` + mid enabled), JSON-encoded sources, REMB, TCC, RTX, opus RED, audio, video, audio-mute, SCTP (lines 181-224). `useSsrcRewriting` additionally needs the `ConferenceConfig.useSsrcRewriting` flag (185).
3. `shouldSuppressForceMute` is true for jigasi without audio-mute support, for jibri, and for visitors (lines 343-344). Consumed by the conference mute path (JitsiMeetConferenceImpl.java:1693-1701).

### Source signaling

4. `SourceSignaling` is initialized with the participant's audio/video support and the `stripSimulcast` config (lines 100-104).
5. `addRemoteSources`/`removeRemoteSources` are no-ops when SSRC rewriting is enabled, because the bridge signals sources to the endpoint directly (lines 247-251, 304-308). Otherwise they update the pending set and, if the Jingle session is active, schedule a signaling task (252-257, 309-314).
6. Only one delayed signaling task exists at a time; its delay is `ConferenceConfig.getSourceSignalingDelayMs(conference.participantCount)`, a size-scaled floor entry (lines 272-298; jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/ConferenceConfig.kt:88, 118). A delay over 3 s past target logs a warning (280-283).
7. `sendQueuedRemoteSources` takes the delta from `sourceSignaling.update()` and sends one `source-add` or `source-remove` per action over the Jingle session (lines 319-337).
8. `resetSignaledSources` returns the filtered set for the initial offer after resetting both signaling maps (lines 264-266; SourceSignaling.kt:89-93).

### Rate limiting

9. Two independent `RateLimit` instances share the same configured values but separate budgets: full restarts (`session-terminate` with restart) and in-place ICE restarts, so a burst of one cannot exhaust the other (lines 116-132, 227-230).

### Inbound Jingle routing (inner `JingleRequestHandlerImpl`)

10. Every handler first rejects IQs for a stale session with `item_not_found` ("jingle session no longer active") (lines 382-387).
11. `source-add`: forbidden for visitors; empty sources ignored; `SenderCountExceededException` maps to `resource_constraint`, `ValidationFailedException` to `bad_request` (lines 389-414). `source-remove`: empty ignored, validation failure maps to `bad_request` (416-435).
12. `session-accept`/`transport-accept`: a replaced session is rejected with `gone`; visitor sources rejected with `forbidden`; `initial-last-n` is read from the `video` content; validation failure maps to `bad_request` (437-465).
13. `session-info`: a `bridge-session` extension with `ice-restart=true` routes to the in-place restart; otherwise an `ice-state` of `failed` increments `participantsIceFailed` and calls `conference.iceFailed`; unknown ice-state values are logged and ignored (467-484).
14. In-place ICE restart: rejected with `feature_not_implemented` when disabled, `resource_constraint` when rate-limited, `item_not_found` on unknown bridge-session id; each rejection increments `IceRestartMetrics.failed` (494-522).
15. `session-terminate` with restart requested: the termination always proceeds; the re-invite is skipped when rate-limited and the IQ answers `resource_constraint` (524-549).
16. `transport-info`: jigasi always gets through (it trickles ICE credentials before `session-accept`, and stale-session checks only warn); non-jigasi early/stale transport-info only warns; a missing transport is `bad_request`; the transport forwards to `conference.updateTransport` (551-578).
17. `createNewJingleSession` terminates any existing session and creates a fresh `JingleSession` with a generated SID on the member's room XMPP connection, with JSON-encoded sources when configured and supported (363-379).

### Lifecycle plumbing

18. `setInviteRunnable` cancels the previous invite runnable under a lock; `inviteRunnableCompleted` clears it only when identical (156-179).
19. The `sources` getter delegates to the conference's shared map (`getSourcesForParticipant`); the participant owns no source state itself (240-241; JitsiMeetConferenceImpl.java:1001).
20. `getDebugState` reports id, optional `source_signaling`, `stats_id`, invite-runnable status, and jingle session state (350-358).

## Rust design

`struct Participant` owned by the `Conference` actor (see [jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java] record). It holds: `endpoint_id`, `muc_jid`, `supported_features: FeatureSet` (bitflags), `jingle_session: Option<JingleSessionHandle>`, `SourceSignaling`, two `RateLimiter`s, and the invite-runnable cancellation token (`tokio_util::sync::CancellationToken`).

The inner handler becomes an async function `handle_jingle_iq(participant, iq) -> Result<(), JingleError>` on the actor; `JingleError` maps to the stanza conditions in facts 10-16 exactly (`item_not_found`, `forbidden`, `resource_constraint`, `bad_request`, `gone`, `feature_not_implemented`). The delayed source-signaling task becomes a `tokio::time::sleep` abort handle stored in the actor, preserving the single-task coalescing of fact 6. Wire-visible error mapping and visitor restrictions are ported verbatim; they are what stock clients see.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep upstream's single delayed-signaling task (coalescing) and run it as one actor timer instead of a shared scheduled pool | One timer per signaling burst across all participants; no pooled-thread park per participant | low | Checklist item 3 and 6: upstream already coalesces (fact 6); the port must not regress it under source churn |
| Feature predicates become bitflags on a `u32`, computed once at construction | Zero-allocation capability checks per IQ | low | Checklist item 1: each `source-add`/`session-accept` consults several predicates (facts 2, 11-12) |

Packet-path techniques S1-S8 do not apply (control plane only). What breaks first at 10x scale: the `source-add` fan-out per join goes through this object per participant; keep the coalescing delay and the SSRC-rewriting short-circuit (fact 5), which removes signaling entirely for rewriting deployments.

## Tests and fixtures

Port `ConferenceTest` and `IceRestartTest` (they drive `Participant` through the fake XMPP stack) plus `SourceSignalingTest` (the delta logic of facts 4-8). Fixtures: `jingle/` (`source-add`/`source-remove`/`session-info` with `bridge-session`/`ice-state`, error responses per facts 11-16), `muc-presence/` (occupant presence with caps feeding the `Features` set). Risk is high; the error-mapping fixtures are the review gate.

## Open questions

1. Whether `signalQueuedSourcesTask` cancellation on participant termination is handled elsewhere (no cancel call in this file); confirm the port must drain or drop the pending task in `Conference::terminate_participant`. Resolve by tracing `terminateParticipant` (JitsiMeetConferenceImpl.java:1171-1209). resolved: no cancel call exists in Participant.kt (grep: only schedule at :254 and clear at :274); upstream lets the one-shot task fire on a terminated participant — the port drops the pending task at terminate (drop is equivalent)
