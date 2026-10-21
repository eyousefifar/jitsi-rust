# JingleSessionPC-notes

Sidecar for [JingleSessionPC.md](JingleSessionPC.md). All cites are `lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts` unless marked.

## 1. Jingle action map (what this session sends and receives)

| Action | Direction | Producer/consumer | Lines |
|---|---|---|---|
| `session-initiate` | send (P2P initiator only) | `invite()` creates offer, `_sendSessionInitiate` | 2543-2568, 1444-1476 |
| `session-accept` | send (responder) | `_sendSessionAccept` after `acceptOffer` O/A cycle | 1357-1433 |
| `transport-info` | send + receive | candidate drip (P2P), ICE restart credentials (JVB) | 1018-1130, 1312-1348 |
| `source-add` / `source-remove` | send + receive | SDP diff (`notifyMySSRCUpdate`), incoming via `addRemoteStream`/`removeRemoteStream` | 1601-1681, 540-595, 2052-2054, 2764-2766 |
| `content-modify` | send + receive (P2P only in practice) | `_sendContentModify`, `modifyContents` | 971-1010, 2578-2609 |
| `session-info` | send (JVB only) | `restartIce` with `bridge-session ice-restart` | 1782-1835 |
| `session-terminate` | send | `terminate`, with `bridge-session restart` for JVB | 3094-3150 |

`strophe.jingle.js` is the receive-side dispatcher. It rejects Jingle IQs for unknown sids with `item-not-found`, rejects a from-JID mismatch, and treats a duplicate sid as `service-unavailable` (strophe.jingle.js:143-215). It converts a legacy `json-message` offer into standard Jingle sources before dispatch (`expandSourcesFromJson`, strophe.jingle.js:201-223). The `isP2P` decision is purely the remote resource name: `focus` means the JVB session (strophe.jingle.js:196-197).

## 2. The modification queue discipline

One `AsyncQueue` (`modules/util/AsyncQueue.ts`) guards every peerconnection mutation:

- Paused at construction (JingleSessionPC.ts:503-504). Tasks queue but do not run until the first O/A finishes: resumed on `session-accept` ack (1989) or after `setAnswer` (2901).
- Queued operations: add/remove remote streams (594), add/remove local tracks (636, 2105), ICE candidates (2043), wedge recovery (916), `onnegotiationneeded` renegotiation (2501), `setVideoCodecs` renegotiation (3087), `removeRemoteStreamsOnLeave` (2794), `replaceTrack` (2854), and the ICE restart apply task (1952).
- `close()` clears pending tasks, queues the pc close, then calls `shutdown()` so no task can be queued after close (2171-2187). Tasks observing `ClearedQueueError` resolve instead of reject, because termination makes them obsolete (641-644, 2109-2114, 2858-2863).
- Renegotiation within a task is one `_renegotiate()` call; the queue serializes whole O/A cycles, so two source updates can never interleave half an O/A (fact established by construction at 594-595).

Port rule for a Rust test client: the queue is a single-consumer command channel, and `close` must drain-or-drop pending commands deterministically in this order: clear, close pc, seal.

## 3. In-place ICE restart, end to end

1. Trigger: `JitsiConference` calls `restartIce(reason)` (or the API default). Guards: JVB only, `_bridgeSessionId` known, session not ended (1782-1793).
2. Client sends `session-info` + `<bridge-session ice-restart="true" id="..."/>` (1798-1810). Jicofo relays to the bridge over colibri2.
3. The bridge creates a NEW ICE agent while the old one carries media. Its transport reaches the client as a `transport-info` whose `<transport>` carries `ufrag`, `pwd`, candidates, and `ice-generation` (1837-1858).
4. Apply task, generation-guarded (`generation <= _lastIceGeneration` is dropped, 1892-1898):
   - patch the current remote description: substitute the new ICE credentials, strip ALL candidate lines (`SDPUtil.replaceIceCredentialsAndStripCandidates`, 1914);
   - run a normal `_renegotiate` on the patched offer, so the client stays answerer and its own credentials rotate (1920);
   - only then `addIceCandidate` the bridge's candidates. Adding them with the offer would tear down the selected pair and break make-before-break (1924-1927, upstream cites issues.webrtc.org/543082385);
   - send back a `transport-info` with the client's new ufrag/pwd tagged with the same `ice-generation`; the bridge is ICE controlling and needs them to authenticate its checks (1931-1932; comment 1302-1311).
5. `_lastIceGeneration` starts at 0 and only counts in-place restarts; the initial transport carries no generation (408-416). Duplicates or reordered pushes are dropped by the monotonic guard.
6. Instrumentation: optional stats sampler at 100 ms for 3 s (`testing.debugIceRestart`), logging byte deltas, freeze/PLI counters, selected pair, and STUN check counts, all prefixed `[ice-restart]` (59-78, 1146-1253).

Server obligation: if our focus accepts `ice-restart` it MUST return the new transport as a generation-tagged `transport-info`, and the bridge MUST NOT reuse credentials across generations. Rejecting the `session-info` is the documented fallback signal to a full terminate-and-reinvite (1779-1781).

## 4. Source-name and SSRC rewriting lifecycle

- Legacy mode (no rewriting): the offer itself carries `<source>` elements; `_processSourceMapFromJingle` reads them, sets `_signalingLayer` SSRC owners, and `source-add`/`source-remove` are renegotiation triggers (695-838).
- Rewriting mode: the bridge channel delivers `mappedSources`; `processSourceMap` mints local m-line/msid identities (`remote-video-N`, `remote-audio-N` counters, 471-485, 2722-2749), synthesizes a `content` node, and routes it through the normal `source-add` path. An RTX SSRC becomes a `ssrc-group` with `semantics=FID` (2727-2744).
- A remap (same SSRC, new owner/source) is a swap: remove the old source from the remote description, add the new one, re-apply presence-derived mute and videoType, and emit `TRACK_OWNER_SET` (2679-2705).
- On participant leave under rewriting the track keeps its m-line slot; `JitsiConference.onMemberLeft` skips renegotiation (JitsiConference.ts:4030-4051, per the JitsiConference record fact 14).
- The audio wedge watchdog (`RemoteAudioWedgeDetector`) runs only on JVB + rewriting + not start-silent, starts once on first connect (674-686), and its recovery re-resolves the track by SSRC at execution time so a remapped slot is never recycled with stale metadata (856-917).

## 5. Error handling shape

`newJingleErrorHandler` builds `{code, reason, msg, session}` from the error stanza, maps a null response to `reason: 'timeout'`, and swallows `item-not-found` errors that arrive after ENDED (a remote peer flushing its queue after terminate) (1493-1541). `handleStropheError` does centralized logging plus an RTCStats entry (see [StropheErrorHandler.md](StropheErrorHandler.md)). `session-accept` timeout additionally emits `SESSION_ACCEPT_TIMEOUT`, which drives the restart path (1404-1412).

## 6. Fields a port must keep

`_bridgeSessionId`, `_lastIceGeneration`, `_sourceReceiverConstraints`, `_localSendReceiveVideoActive`/`_remoteSendReceiveVideoActive`, `numRemoteVideoSources`/`numRemoteAudioSources` (msid counters), `wasConnected`, `wasstable`, `isReconnect`, `lasticecandidate` (end-of-gathering latch). Each is read by a fact above; dropping any changes wire-visible behavior or recovery semantics.
