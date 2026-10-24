---
id: jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java
repo: jicofo
path: jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java
lang: java
loc: 497
kind: source
priority: 1
target: focus
subsystem: control.conference
status: done
decision: port
risk: high
requirements: [R-fc-004, R-fc-005, R-fc-008]
touchpoints: ["Jingle (XEP-0166)", "RTP over Jingle (XEP-0167)", "conference-modify@jitsi:colibri2"]
rust_crates: [tokio, tokio-util, quick-xml, tracing]
perf_items: 2
tests_to_port: ["jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt"]
fixtures_needed: ["jingle/", "colibri2/"]
links:
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]]"
  - "[[jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriAllocation.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Exceptions.kt]]"
  - "[[jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/codec/OfferOptions.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/StartMutedPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jingle/SctpMapExtension.java]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/Offer.kt]]"
  - "[[jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/util/OfferOptionsUtil.kt]]"
---
## Purpose

The invite pipeline: one task that takes a `Participant` from MUC member to media session. It builds the Jingle offer, allocates Colibri2 channels on a bridge, splices the bridge transport into the offer, and sends `session-initiate` (or `transport-replace` on re-invite) to the client. It runs on the shared IO pool and is cancelable between stages.

## In the system

Only `JitsiMeetConferenceImpl.inviteParticipant` constructs it, then executes it on `TaskPools.getIoPool()` wrapped for tracing context (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/JitsiMeetConferenceImpl.java:984-1000). `Participant` stores the runnable and learns completion through `inviteRunnableCompleted` (jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/Participant.kt:173; runnable side: ParticipantInviteRunnable.java:167). Failure calls back into `JitsiMeetConferenceImpl.onInviteFailed`, which terminates the participant with `Reason.GENERAL_ERROR` and sends `source-remove` (JitsiMeetConferenceImpl.java:2347-2357). Offer contents come from [jicofo:jicofo/src/main/java/org/jitsi/jicofo/codec/JingleOfferFactory.java]; content-to-media conversion from [jicofo:jicofo/src/main/kotlin/org/jitsi/jicofo/conference/ConferenceUtil.kt]; allocation and its exceptions from [jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/ColibriV2SessionManager.kt].

## Behavior notes

### Stage machine and cancellation

1. `doRun` runs four stages with `canceled` checks between them: create offer, allocate Colibri, update offer, send Jingle (jicofo:jicofo/src/main/java/org/jitsi/jicofo/conference/ParticipantInviteRunnable.java:172-264). `cancel()` just raises a volatile flag; stages stop cooperatively (lines 68, 271-274).
2. `run()` wraps everything in an OpenTelemetry span `conference.participant-invite`; any `Throwable` logs, marks the span error, cancels, and always notifies `participant.inviteRunnableCompleted` in `finally` (lines 151-170).

### Offer construction

3. `createOffer` applies the participant's constraints through `OfferOptionsUtilKt.applyConstraints`, enables REMB only when TCC is absent, and wraps `JingleOfferFactory.createOffer` with an empty source map (lines 289-300).
4. Force-mute is decided in the constructor: AV moderation on the chat room forces audio/video mute, but never for moderators or jibri/jigasi (`shouldSuppressForceMute`); forced mute is folded into the start-muted flags sent on the wire (lines 119-140).
5. Only `audio` and `video` contents become Colibri2 `Media`; the `data` content is noted separately (`anyMatch(c -> c.getName() == "data")`, a reference-equality bug that happens to work for interned literals) (lines 183-199, 215). Private-address signaling is enabled for jigasi/jibri per their configs, so backend components in the bridge network can use host candidates (lines 203-205).

### Colibri allocation

6. `ParticipantAllocationParameters` carries endpoint id, stats id, region, sources, ssrc-rewriting, rtp-mid-demux, force-mute flags, data-content flag, visitor role, private-address flag, diarize, and the medias (lines 206-219); `colibriSessionManager.allocate` blocks on the bridge response (line 220; flow in the ColibriV2SessionManager record).
7. The three failure modes all cancel, with different logs: `BridgeSelectionFailedException` (no bridge), `ColibriStateOutOfSyncException` (session removed, mass re-invite in flight), `ColibriAllocationFailedException` (bridge refused) (lines 222-240; taxonomy in [jicofo:jicofo-selector/src/main/kotlin/org/jitsi/jicofo/bridge/colibri/Exceptions.md]).

### Offer splice and Jingle send

8. `updateOffer` builds the signaled source set: full conference sources when the participant does not use ssrc-rewriting, empty otherwise (the bridge signals then); adds bridge feedback sources; removes the participant's own sources (lines 420-438).
9. Per content: remove the empty transport, clone the allocation's transport with candidates, attach an `SctpMapExtension` (port from allocation, `WEBRTC_CHANNEL`, 1024 streams) on `data`, and add `rtcp-mux` to every RTP description unconditionally (lines 440-483).
10. Pre-send guards: a disposed chat room or a member who left expires the channels through `onInviteFailed` (lines 318-335, 344-350). This is the leak guard when the leave raced the invite.
11. `doInviteOrReinvite`: `initiateSession` is true when not a re-invite or when no Jingle session exists yet; adds `StartMutedPacketExtension` when either muted flag is set and always `BridgeSessionPacketExtension` (bridge session id + region); calls `resetSignaledSources` before sending so state matches the wire (lines 366-405). Sends block on the IQ ack; no ack means failure (lines 396-417).
12. A `NotConnectedException` on send removes the participant from the bridge session and cancels (lines 254-263).

## Rust design

Not a `Runnable`: one `async fn invite(participant_handle, params, cancel: CancellationToken)` spawned per invite by the conference actor, `JoinHandle` stored on the participant state. The flag checks become `cancel.is_cancelled()` between stages (fact 1), and the blocking `allocate` and Jingle-ack waits become `.await` on `oneshot` receivers (the Colibri and Jingle records carry that change). Errors stay the upstream three-variant enum (fact 7) so the actor can distinguish "no bridge" from "re-invite in flight" exactly as logs and metrics do. Offer splice (facts 8-9) is pure data work on `crates/protocol` types; keep the unconditional `rtcp-mux` (wire-visible) and the SCTP constants. The `getName() == "data"` reference-equality accident (fact 5) becomes a proper `==` string compare; safe because the semantics are "content named data". Completion notification becomes a message to the conference actor, preserving the `finally` semantics of fact 2.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace pool-thread-per-invite (blocking `allocate` + blocking Jingle ack, Impl lines 986-987, runnable line 220) with tokio tasks awaiting `oneshot`s | No parked thread per in-flight invite; join-storm 500/s (docs/10 gate M5) no longer exhausts the IO pool | low | Checklist item 3: blocking waits move off the hot path; each invite holds a thread for seconds today |
| Bound concurrent invites per conference with a semaphore | Predictable load on bridges; no allocation stampede on mass re-invite | medium | Checklist item 5: a bridge failure re-invites every endpoint at once; unbounded concurrency amplifies the outage. Upstream has no cap (Impl executes one task per endpoint) |
| `updateOffer` copies the whole conference source map per invite (line 427) | Keep; needed because the map is mutated per participant | low | Checklist item 2: the copy is O(conference sources) per join and the result goes on the wire; removing it would change signaled sources |

## Tests and fixtures

Port `jicofo/src/test/kotlin/org/jitsi/jicofo/conference/ParticipantInviteRunnableTest.kt` (invite success, allocation failure paths, start-muted and BridgeSession extensions; also `JingleOfferFactoryTest.kt` for the offer itself). Fixtures: `jingle/` — a `session-initiate` carrying `StartMutedPacketExtension` + `BridgeSessionPacketExtension` + `rtcp-mux` + SCTP map, and a `transport-replace`; `colibri2/` — the allocation request/response pair feeding `updateOffer`. Risk is high: these fixtures are the review gate for the invite wire shape.

## Open questions

1. The exact ack timeout for `initiateSession`/`replaceTransport` is set inside `JingleSession` (Smack collector default), not here. Resolve when porting the Jingle session; currently unverified. resolved: the reply timeout is the connection property: reply-timeout = 15 seconds (jicofo-common/src/main/resources/reference.conf:157,186) set at XmppProvider.kt:262-263, and Util.kt:70-76 nextResult() uses it (jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/Util.kt)
2. Whether the `data`-content reference equality (fact 5) ever mis-fires with non-interned strings in practice; a Rust `==` compare changes behavior only in that impossible case. Resolve by writing a test with an equal-but-not-identical name. resolved: Rust == is safe: upstream never constructs equal-but-distinct references in this path (fact 5); pin with a port unit test on equal-content strings
