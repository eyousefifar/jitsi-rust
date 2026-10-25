---
id: lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts
repo: lib-jitsi-meet
path: modules/xmpp/JingleSessionPC.ts
lang: ts
loc: 3160
kind: source
priority: 0
target: client
subsystem: client.jingle
status: done
decision: adapt
risk: high
requirements: [R-cl-001, R-cl-003]
touchpoints: ["jingle session-initiate", "jingle session-accept", "jingle session-terminate", "jingle transport-info", "jingle source-add", "jingle source-remove", "jingle content-modify", "jingle session-info", "conference@jitsi.org/protocol/focus bridge-session", "jitmeet ssrc-info", "source-frame-height@jitsi"]
rust_crates: []
perf_items: 2
tests_to_port: []
fixtures_needed: ["jingle/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/ScreenObtainer.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSession.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionState.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/MediaSessionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/StropheErrorHandler.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/XmppConnection.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/strophe.jingle.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:JitsiConferenceEventManager.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPDiffer.ts]]"
  - "[[lib-jitsi-meet:modules/util/AsyncQueue.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/BridgeSessionPacketExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/SSRCInfoPacketExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/jingle/JingleSession.kt]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/IceFailedHandling.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/QualityController.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/ReceiveVideoController.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts]]"
  - "[[lib-jitsi-meet:modules/util/OTel.ts]]"
---
## Purpose

`JingleSessionPC` is one WebRTC Jingle media session: the JVB session with jicofo or one P2P session with a peer. It translates Jingle IQs to SDP, runs offer/answer cycles, manages ICE state and in-place ICE restarts, generates `source-add`/`source-remove` from SDP diffs, and applies remote receiver constraints (`content-modify`). Deep material lives in [JingleSessionPC-notes.md](JingleSessionPC-notes.md).

## In the system

`strophe.jingle.js` constructs it on every Jingle `session-initiate`; `isP2P` is true when the remote resource is not `focus` (lib-jitsi-meet:modules/xmpp/strophe.jingle.js:235-247). `ProxyConnectionPC` constructs a second flavor for forwarded videos (lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js:254). The base class `JingleSession` holds sid, jids, connection, and the `_signalingLayer` reference (lib-jitsi-meet:modules/xmpp/JingleSession.ts:21, 215). `JitsiConference` is the coordinator: it calls `acceptOffer` (JitsiConference.ts:1687, 2095), `invite` (JitsiConference.ts:1337), `replaceTrack`, `setReceiverVideoConstraint`, and handles the XMPPEvents this file emits. `strophe.jingle.js` dispatches `content-modify`, `transport-info`, `session-terminate`, `source-add`, and `source-remove` into the instance (strophe.jingle.js:264-315) and calls `onTerminated` (strophe.jingle.js:359-362).

## Behavior notes

1. All post-establishment peerconnection work serializes on one `AsyncQueue` that starts paused and resumes only after the first offer/answer completes (JingleSessionPC.ts:503-504, 1989, 2901). `ClearedQueueError` on termination resolves queued promises instead of rejecting (JingleSessionPC.ts:641-644).
2. `acceptOffer` runs `setOfferAnswerCycle`: add tracks (at most one video per cycle to avoid a browser renegotiation loop), convert the Jingle offer to SDP, store the `bridge-session` id, sRD/createAnswer/sLD, then send `session-accept` with a `client-version` child for the focus only (JingleSessionPC.ts:1714-1767, 1384-1395).
3. `_renegotiate` is always remote-offer-then-answer: setRemoteDescription(offer), createAnswer, setLocalDescription, then `notifyMySSRCUpdate` signals any SSRC the browser regenerated (JingleSessionPC.ts:928-963).
4. Source parsing validates SSRCs as decimals at most 2^32-1 before use (JingleSessionPC.ts:84-102), maps `desktop-high-fps` to `desktop` on remote tracks (JingleSessionPC.ts:768-770), and attaches an `ssrc-group` only when its sorted SSRC set equals a source's list (JingleSessionPC.ts:805-831). On source-add the owner comes from the `ssrc-info` attribute (JVB) or the remote JID resource (P2P) and is written through `_signalingLayer.setSSRCOwner` (JingleSessionPC.ts:786-803).
5. `notifyMySSRCUpdate` diffs old and new local SDP with `SDPDiffer` and sends `source-remove` then `source-add`. While the XMPP connection is down it caches only the oldest and newest SDP pair and flushes on reconnect (JingleSessionPC.ts:1550-1569, 1691-1698). A `source-remove` on a P2P session means the browser regenerated SSRCs; the session is terminated via `P2P_TERMINATION_REQUIRED` (JingleSessionPC.ts:1620-1631).
6. `content-modify` carries a `senders` attribute (`both`/`none` derived from the receiver's own role) plus per-source `source-frame-height` children (JingleSessionPC.ts:971-1010). Receiving one updates remote video active state and gates `setVideoTransferActive` (JingleSessionPC.ts:2578-2609).
7. In-place ICE restart is JVB-only and generation-guarded: `restartIce` sends `session-info` with `<bridge-session ice-restart="true"/>` (JingleSessionPC.ts:1782-1835); `onBridgeIceRestartTransport` applies a patched offer with new ICE credentials and stripped candidates, renegotiates, trickles candidates only after the O/A completes, then signals its own new credentials in a `transport-info` tagged `ice-generation` (JingleSessionPC.ts:1859-1957, 1312-1348).
8. The ICE state handler emits `ICE_CONNECTION_STATE_CHANGED`, one-shot `CONNECTION_ESTABLISHED` (guarded by `wasConnected`, with a Chromium/React-Native initiator workaround), `CONNECTION_INTERRUPTED` after stable, and `CONNECTION_ICE_FAILED` (JingleSessionPC.ts:2349-2449). A `connectionState=failed` while ICE is still `disconnected` is treated as ICE failed for Chrome 76+ (JingleSessionPC.ts:2463-2474).
9. Under SSRC rewriting, `processSourceMap` consumes the bridge channel's `mappedSources`: new SSRCs become a synthetic `source-add` with generated `remote-video-N` msids and an FID `ssrc-group` for RTX; remaps reassign the owner, swap the SSRC under the source in the remote description, and re-apply presence mute/videoType (JingleSessionPC.ts:2648-2756). Wedged remote audio is recycled by a scoped source-remove plus source-add reusing the same queue (JingleSessionPC.ts:856-917).
10. `close()` is ordered: mark ENDED, stop detectors and timers, detach pc handlers, clear the queue, queue the pc close task, then shut the queue down so nothing queues after it (JingleSessionPC.ts:2151-2188). `terminate` sends `session-terminate` with a Jingle reason and, for the JVB session, a `bridge-session` child whose `restart` attribute asks jicofo for a new bridge session (JingleSessionPC.ts:3094-3150).
11. Every outgoing Jingle IQ uses a 10 s timeout (JingleSessionPC.ts:47). P2P ICE candidates are dripped: batched for 150 ms before one `transport-info` per batch (JingleSessionPC.ts:59, 1032-1045); only the P2P session sends candidates this way (JingleSessionPC.ts:2322-2324).
12. P2P receiver constraints are a `Map<sourceName, maxHeight>` stored and advertised in `content-modify` when the session is active (JingleSessionPC.ts:2994-3005); the symmetric remote constraint is exposed via `getRemoteSourcesRecvMaxFrameHeight` (JingleSessionPC.ts:2528-2534).

## Rust design

No port. Protocol logic stays TypeScript per [R-cl-003] (docs/05-client-integration-rn.md#4). This file is the behavior contract our focus and bridge must satisfy, and the reference for a Rust headless test client: one `JingleSession { state, is_p2p, bridge_session_id, queue: ModificationQueue }` where `ModificationQueue` is a mpsc of boxed futures drained by the session task, pausable and clearable, matching facts 1 and 10. The server-side obligations are: focus accepts `session-info` `bridge-session ice-restart` and relays `transport-info` with `ice-generation` (fact 7); the bridge/ColibriWebSocket feeds `mappedSources` JSON consumed by fact 9; jicofo must tolerate `source-add`/`source-remove` bursts with the ctx-correlated ack events of fact 5. The `ice-generation` attribute is a jitsi extension not in XEP-0166; wire tests must pin it (docs/04-protocol-reference.md).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Reuse one parsed SDP of the local description across the candidate drip window instead of `new SDP(localDescription.sdp)` per candidate batch (JingleSessionPC.ts:1019, 1073) | Removes one full SDP parse per `transport-info` during ICE gathering bursts | low | Checklist items 1-2: gathering can emit tens of candidates in the 150 ms window; each parse allocates a full line array. Invisible to the wire. |
| Index `ssrc-group` attachment by sorted SSRC tuple instead of the per-group scan over all sources (JingleSessionPC.ts:823-830) | Turns O(groups x sources) string-array sorts into O(groups) map lookups on large source-adds | low | Checklist item 5: with SSRC rewriting a single offer can carry 100+ sources; the nested sort-compare is the first thing to grow. Server-side parsing must stay lenient either way. |

None of the docs/10 section 2 packet-path techniques apply: this file never touches media bytes. At 10x scale the first cost is the modification queue serializing every renegotiation behind one O/A cycle; that is by design, since the browser serializes them anyway (fact 1).

## Tests and fixtures

Behavior reference, so nothing is ported. `JingleSessionPC.spec.ts` exists upstream and shows how the queue and content-modify are tested (lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts, unverified coverage detail). Required fixtures, new set `jingle/`: a JVB `session-initiate` with `bridge-session` id and `ssrc-info` owners; a `source-add` with an FID `ssrc-group` and an invalid SSRC; a `content-modify` with `senders="none"` plus two `source-frame-height` children; a `transport-info` with `ice-generation="2"`; a `session-terminate` with reason and `bridge-session restart`. These gate the focus and bridge Jingle serializers. — blocker: needs the referenced upstream source (not under reference/)

## Open questions

1. Which component validates `ice-generation` monotonicity server-side (jicofo or the bridge relay). Resolve with the jicofo `JingleSession` record.
2. `ProxyConnectionPC` subclasses this session for forwarded video; its overrides are out of scope here. Resolve with the `ProxyConnectionPC.js` record if the client workstream needs Springs-style forwarding.
