# TraceablePeerConnection-notes

Sidecar for `TraceablePeerConnection.md` (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts). Deep material that did not fit the record budget. Fact numbering here is local.

## 1. The two signaling eras

The class carries two complete source-signaling models behind one flag, `FeatureFlags.isSsrcRewritingSupported()` (TraceablePeerConnection.ts:1523, 1783, 1891, 2933).

- Legacy mode: one audio and one video m-line per remote endpoint direction set. Tracks are keyed by endpoint id and media type (`remoteTracks` map, TraceablePeerConnection.ts:184-185). The signaling layer resolves an SSRC to an owner (`getSSRCOwner`, TraceablePeerConnection.ts:1724). Every source-add for a new remote source means a new m-line, so every join renegotiates.
- Rewriting mode: the bridge hands out one rewritten SSRC per receive slot, so the client tracks are keyed by SSRC (`remoteTracksBySsrc`, TraceablePeerConnection.ts:325, 1827-1829). `addRemoteSsrc` (2982-2990) tells `JingleSessionPC` whether a signaled SSRC is new; only a new SSRC needs a fresh m-line. A remap of the same SSRC onto another source name stays in place. This is the client half of the bridge slot model in docs/02-media-plane.md#4.4.

Consumers must not mix the two registries: `getRemoteTracks` branches on the flag (1523-1553), `getTrackBySSRC` branches (1607-1630), and `close` branches (2933-2947).

## 2. SDP transform pipelines (order matters)

Local answer or offer handed to Jingle:

1. `createOffer`/`createAnswer` -> `_createOfferOrAnswer` (1198-1294). Before the WebRTC call: `setCodecPreferences` per transceiver, sorted by `codecList`, ULPFEC and RED removed on P2P (1250-1278). After success, on browsers that munge simulcast: `SdpSimulcast.mungeLocalDescription` (three SSRCs per video sender) and `RtxModifier.modifyRtxSsrcs` (1209-1227). Then `_processAndExtractSourceInfo` caches the SSRC map (1230).
2. `getLocalDescription` (2041-2061), read by `JingleSessionPC` to build Jingle content: `injectSsrcGroupForSimulcast` when not P2P, then `LocalSdpMunger.transformStreamIdentifiers` with `_localSsrcMap`. The munger maps browser msids to stable `${endpointId}-${mediaType}-${index}` msids so mute, replaceTrack, and attach or detach do not emit SSRC updates (constructor comment, TraceablePeerConnection.ts:499-504).
3. `setLocalDescription` (2703-2727): `_mungeDescription(local)` first (Opus fmtp, codec order, b=AS), then ufrag change detection (`LOCAL_UFRAG_CHANGED`).

Remote offer or answer from Jingle:

1. `setRemoteDescription` (2735-2771): `insertUnifiedPlanSimulcastReceive` (three recv rids per local video m-line) when spatial scalability is on, `ensureCorrectOrderOfSsrcs` always, then `_mungeDescription(remote)` which additionally strips `sdes:mid` on Firefox. Success detects ufrag change (`REMOTE_UFRAG_CHANGED`, emitted for logging; it has no in-repo consumer).
2. `getRemoteDescription` (2066-2082): P2P only, `_adjustRemoteMediaDirection` (893-930) rewrites directions per m-line from local and remote source counts. JVB descriptions pass through unchanged.

The munge-on-read getters mean one WebRTC description can surface in several Jingle-shaped variants during a single negotiation. Open question 1 in the record asks about idempotence.

## 3. replaceTrack state machine

`replaceTrack(oldTrack, newTrack, isMuteOperation)` returns whether renegotiation is needed (2412-2553). Transceiver selection, in priority order (2430-2469):

1. Old track present and unmuted: reuse the transceiver whose sender holds the old track.
2. New local source (no old track): reuse a free recvonly transceiver; P2P accepts `recvonly` current direction, JVB requires `inactive` and not stopped.
3. Mute or unmute: P2P picks by source-name index; JVB uses the cached mid for an old track, or the source-name index for a new one.

After `sender.replaceTrack` succeeds: mute operations only send an rtcstats entry (2478-2483); real replacements update `localTracks`, `localTrackTransceiverMids`, and `_midsWithSentTrack` (2484-2497); old-to-new replacement carries the SSRC mapping over so no renegotiation changes the SSRC (2504-2513). Direction is then set by `getTransceiverDirection` (674-687): `sendrecv` with a track, except Firefox audio suspension and Firefox track removal, which keep `sendrecv`. The return value is `this.isP2P` (2551): JVB track changes need a Jingle round (source-add or source-remove), P2P track changes need none.

## 4. Browser workaround inventory

Each entry is a behavior our servers must tolerate, because our test fleet will include these browsers.

| Workaround | Trigger | Lines |
|---|---|---|
| Firefox reversed simulcast SSRC order (desktop still reversed after FF117) | camera pre-117, desktop always, when no scalability API | TPCUtils.ts:237-242, surfaced through `_getVideoStreamEncodings` |
| Firefox missing `SIM` group | added in `_processAndExtractSourceInfo` and `injectSsrcGroupForSimulcast` | TraceablePeerConnection.ts:1979-1987; TPCUtils.ts:658-706 |
| Firefox no `sendEncodings` before FF110 | encodings set via `setParameters` after addTrack | TraceablePeerConnection.ts:2170-2174, 2546-2549 |
| Firefox FF110+ rejects encodings length or rid changes | skip sender update on mismatch | TraceablePeerConnection.ts:768-772 |
| Firefox audio ignores `encoding.active=false` (<=153) | suspend via transceiver direction | TraceablePeerConnection.ts:674-687, 806-832 |
| Firefox removal to `recvonly` drops SSRCs | keep direction `sendrecv` on removal | TraceablePeerConnection.ts:685-686, comment 2521-2536 |
| Firefox `sdes:mid` demux failure | strip from remote SDP | TPCUtils.ts:341-355 |
| Safari stops sending desktop with one layer active | screenshare capping disabled on WebKit | TPCUtils.ts:326-330 |
| Chrome `setParameters` transaction id reset | serialize all video sender updates | TraceablePeerConnection.ts:1039-1046 |
| Chrome H264 rejected by codec-selection API | fall back to SDP munging for codec order | TraceablePeerConnection.ts:2597-2602 |
| react-native-webrtc returns app-passed SDP | clear stale `b=AS` lines on every munge | TPCUtils.ts:984-990 |

## 5. Sender constraint flow (bridge -> encoder)

The bridge's `SenderSourceConstraintsMessage` (docs/02-media-plane.md#7) reaches the encoder through this chain: `JingleSessionPC.setReceiverConstraints`-driven bridge messages -> `RTC`/`QualityController` -> `setSenderVideoConstraints(height, track)` (2785-2805) -> cached `_senderMaxHeights` per source name -> `_updateVideoSenderEncodings` (1057-1170) -> `TPCUtils.calculateEncodings*` -> `sender.setParameters`. Properties of the chain:

- The last height per source survives muting; a muted track skips the update (2794-2799).
- The update is skipped entirely when no encoding field would change (`needsUpdate`, 1087, 1160-1162).
- On success the track's `maxEnabledResolution` updates and `LOCAL_TRACK_MAX_ENABLED_RESOLUTION_CHANGED` fires (1166-1169), which feeds `calculateExpectedSendResolution` (2619-2647) and the bridge-side content-change messages.

Wire compatibility rule: the bridge may send any target height, and the client maps it onto the fixed encoding ladder of `TPCUtils`. The bridge must not assume a height maps to a specific layer count (R-mx-004 for the server side of the same contract).

## 6. Stats and tracing

- Optional per-second `getStats` poll retained in `this.stats` with a 300-entry cap per id (`maxstats`, TraceablePeerConnection.ts:492-495, 615-633, 1357-1377). The record's first performance item targets its `shift()` churn.
- The `trace` function appends every SDP and state change to `updateLog` (549-557). It is diagnostics only; it never gates behavior.
- `getAudioLevels` reads `RTCRtpReceiver.getSynchronizationSources()` per poll and returns SSRC-keyed linear audio levels (1431-1452); the conference speech-activity path consumes it.
- `_selectedTransportCost` records the selected candidate pair cost from the stats collector (3021-3033); P2P vs JVB transport decisions read it.

## 7. Sequencing hazards worth porting to conformance tests

1. Sender update chain: a bridge constraint burst must serialize, not interleave, or Chrome drops updates (fact 12 of the record).
2. SSRC reuse: remove-then-add of the same audio SSRC (wedge recovery, JingleSessionPC.ts:841-923) must map onto the existing slot, not a duplicate rejection (fact 4 of the record).
3. ufrag change events: the in-repo ICE-restart trigger is the `ice-generation`-keyed `transport-info` (strophe.jingle.js:280 → `JingleSessionPC.onBridgeIceRestartTransport`, JingleSessionPC.ts:410-414, 1859-1957), not the ufrag-change events; `REMOTE_UFRAG_CHANGED` has no consumer in the repo.
4. P2P direction adjustment is computed from live track counts at read time (fact 7 of the record); a test must add and remove sources before reading the description.
