---
id: lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts
repo: lib-jitsi-meet
path: modules/RTC/TraceablePeerConnection.ts
lang: ts
loc: 3043
kind: source
priority: 0
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: high
requirements: [R-cl-001, R-cl-003]
touchpoints: ["jingle session-initiate", "jingle session-accept", "jingle source-add", "jingle source-remove", "colibri websocket JSON"]
rust_crates: []
perf_items: 2
tests_to_port: []
fixtures_needed: ["colibri2/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
  - "[[lib-jitsi-meet:modules/RTC/TPCUtils.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/ScreenObtainer.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/LocalSdpMunger.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.spec.ts]]"
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts]]"
  - "[[lib-jitsi-meet:modules/litemode/LiteModeContext.ts]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/ProxyConnectionPC.js]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/SendVideoController.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDPDiffer.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SdpSimulcast.ts]]"
  - "[[lib-jitsi-meet:modules/statistics/RTPStatsCollector.js]]"
---
## Purpose

`TraceablePeerConnection` wraps one `RTCPeerConnection` and is the client's media-session core. It owns the local and remote track registries (both the legacy endpoint-keyed form and the SSRC-rewriting form), the source-signaling SSRC maps, the simulcast and codec sender configuration, the SDP munging pipeline for local and remote descriptions, DTMF, stats, and a full SDP trace log (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts:232-235 admits it outgrew its debug purpose).

This is a behavior reference, not a port target (analysis/ANCHOR.md). The SDP it produces and accepts is the client-offer and client-answer shape that our focus and bridge must parse and satisfy. Deep material lives in [TraceablePeerConnection-notes.md](TraceablePeerConnection-notes.md).

## In the system

`RTC.createPeerConnection` is the constructor caller; `RTC._removePeerConnection` tears it down (RTC.js:376-429; TraceablePeerConnection.ts:2952). `JingleSessionPC` drives it for both the JVB and the P2P session: offer and answer creation, `setLocalDescription` and `setRemoteDescription`, `replaceTrack` and source-map updates. `RemoteAudioWedgeDetector` reads `audioTransferActive` and the remote tracks from it (JingleSessionPC.ts:682; RemoteAudioWedgeDetector.ts:198-229). Inside, it builds one `TPCUtils` (TraceablePeerConnection.ts:457) and one `LocalSdpMunger` (TraceablePeerConnection.ts:504). The `SignalingLayer` pushes presence-driven updates in: `PEER_MUTED_CHANGED`, `PEER_VIDEO_TYPE_CHANGED`, `SOURCE_MUTED_CHANGED`, `SOURCE_VIDEO_TYPE_CHANGED` (TraceablePeerConnection.ts:398-437). Invariant: exactly one bundled DTLS transport per peerconnection (TraceablePeerConnection.ts:384-389, 962-981).

## Behavior notes

1. Transfer-active flags gate everything: `audioTransferActive` starts false only with `startSilent`; `videoTransferActive` starts true (TraceablePeerConnection.ts:256, 292). JingleSessionPC toggles them when a P2P session takes over, and false flips all encodings inactive and the audio direction to `inactive` (fact 11).
2. Two remote-track registries coexist. Under `FeatureFlags.isSsrcRewritingSupported()`, tracks live in `remoteTracksBySsrc` (one entry per rewritten SSRC, duplicates ignored); otherwise in `remoteTracks` keyed by endpoint and media type with a duplicate-track guard (TraceablePeerConnection.ts:1523-1535, 1783-1811).
3. Remote track creation resolves the m-line by transceiver mid or msid, extracts the SSRC from `a=ssrc` lines carrying the stream msid, and resolves owner and source name from the signaling layer; a track without an SSRC owner is rejected (TraceablePeerConnection.ts:1667-1760). Translated audio sources default to unmuted because they are absent from presence (TraceablePeerConnection.ts:1743-1745).
4. Under SSRC rewriting, track removal deletes the `remoteTracksBySsrc` entry only when it still maps to the same track object, so a later source-add reusing the SSRC (the audio wedge recovery) is not discarded as a duplicate (TraceablePeerConnection.ts:1891-1901).
5. `addRemoteSsrc` records each seen remote SSRC and reports whether it is new; JingleSessionPC uses this to decide m-line allocation for rewritten sources (TraceablePeerConnection.ts:2982-2990).
6. `_processAndExtractSourceInfo` parses the local SDP, builds `_localSsrcMap` keyed by source name from the sendonly and sendrecv m-lines, adds a missing `SIM` group (Firefox), and updates `localSSRCs` and `track.setSsrc` only when the primary SSRC changed (TraceablePeerConnection.ts:1921-2004).
7. The local-description getter munges on read: `injectSsrcGroupForSimulcast` when not P2P, then `LocalSdpMunger.transformStreamIdentifiers` with the cached SSRC map (TraceablePeerConnection.ts:2041-2061). The remote-description getter rewrites media directions on read in P2P mode based on local and remote source counts (TraceablePeerConnection.ts:2066-2082, 893-930).
8. `setRemoteDescription` pipeline order: `insertUnifiedPlanSimulcastReceive` when spatial scalability is on, `ensureCorrectOrderOfSsrcs` always, then `_mungeDescription` (Opus fmtp, codec order, b=AS, and Firefox `sdes:mid` strip for remote); success emits `REMOTE_UFRAG_CHANGED` (TraceablePeerConnection.ts:2735-2771). `setLocalDescription` munges and emits `LOCAL_UFRAG_CHANGED` when the ufrag changes (TraceablePeerConnection.ts:2703-2727).
9. Offer and answer creation applies `setCodecPreferences` before the WebRTC call (P2P strips ULPFEC and RED), and on browsers that munge simulcast applies `SdpSimulcast.mungeLocalDescription` and `RtxModifier.modifyRtxSsrcs`; every description is then scanned for source info (TraceablePeerConnection.ts:1198-1294, 1209-1231).
10. `addTrack` uses `addTransceiver` with `sendEncodings` from `TPCUtils.getStreamEncodings` for the initiator and `addTrack` to reuse an unused recvonly transceiver for the responder; it caches the transceiver mid per rtcId and never clears `_midsWithSentTrack`, which `LocalSdpMunger` uses to preserve SSRCs of previously active slots (TraceablePeerConnection.ts:2119-2175, 171-175).
11. `replaceTrack` selects the transceiver by existing sender, by free recvonly slot for a new source, or by cached mid and source-name index for mute operations; it keeps the old SSRC mapping when one track replaces another with no renegotiation, and sets direction through `getTransceiverDirection`, which carries two Firefox workarounds (audio suspension via direction, and `sendrecv` on removal to keep SSRCs) (TraceablePeerConnection.ts:2412-2553, 674-687).
12. Sender constraints: `setSenderVideoConstraints` caches the per-source max height, ignores muted tracks, and chains all video sender updates through one promise because Chrome resets the `setParameters` transaction id (TraceablePeerConnection.ts:2785-2805, 1039-1046). `_updateVideoSenderEncodings` sets `degradationPreference` to `maintain-resolution` only for low-fps screenshare and `maintain-framerate` otherwise, resets scale factors and bitrates in VP9 legacy K-SVC mode, sets the codec through the codec-selection API when available, and skips `setParameters` when nothing changed (TraceablePeerConnection.ts:40-41, 1057-1170).
13. `isSpatialScalabilityOn` is false when `disableSimulcast` is set or when H264 is the preferred codec without H264 scalability support (TraceablePeerConnection.ts:1418-1423). `usesCodecSelectionAPI` is disabled when H264 is first in the codec list because the browser rejects it there (TraceablePeerConnection.ts:2597-2602).
14. `setMediaTransferActive(enable, mediaType)` flips `encoding.active` on every sender with a track; Firefox 153 and below additionally flips the audio transceiver direction, because `encoding.active = false` does not stop Firefox audio (TraceablePeerConnection.ts:2817-2845, 806-832).
15. `setDesktopSharingFrameRate` sets `_capScreenshareBitrate = isSpatialScalabilityOn() && maxFps <= SS_DEFAULT_FRAME_RATE` (TraceablePeerConnection.ts:2275-2279), which drives the screenshare capping rules in `TPCUtils`.
16. `close` unsubscribes signaling events, removes and emits every remote track, removes itself from `RTC`, stops the stats interval, and closes the peerconnection (TraceablePeerConnection.ts:2925-2961).

## Rust design

No port. This file is the heart of the client behavior contract; R-cl-003 keeps it TypeScript (docs/05-client-integration-rn.md#5.4). Our stack consumes it in three ways; the detailed design lives in [TraceablePeerConnection-notes.md](TraceablePeerConnection-notes.md).

1. Server conformance surface. The SDP shapes of facts 6 to 10 are the input contract for `crates/focus` (R-fc-004, R-fc-005) and for `crates/bridge` colibri2 media sections (docs/02-media-plane.md#8). The SSRC-rewriting mode of facts 2, 4, and 5 is the client side of the bridge rewriting behavior in docs/02-media-plane.md#4.4: the bridge must keep one rewritten SSRC per receive slot, and a source-add that reuses an SSRC must map onto the existing slot.
2. Test oracle. Conference tests replay: ufrag-change events on ICE restart (fact 8), source map add and remove ordering, and the `startSilent` audio-inactive direction (fact 1).
3. Rust mirror for our headless test client: model as `Tpc { tracks, ssrc_maps, sender_heights, transfer_active }` over an `str0m`-style session, with the same munging pipeline order.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the `this.stats` history with a ring buffer per stat id; `values.shift()` and `times.shift()` are O(n) per sample at the 300-entry cap, once per second for every report entry (TraceablePeerConnection.ts:1357-1377, 615-633) | Removes quadratic churn on the per-second stats poll | low | Checklist items 1 and 3 (docs/10-performance-playbook.md#5): bounded ring buffer with same retention is wire-invisible. Aligns with docs/10#3 C5 (stats in native, typed snapshot). |
| Snapshot `getRemoteTracks()` once per signaling-event burst; `_sourceMutedChanged` and `_sourceVideoTypeChanged` each build and reverse-scan a fresh array per event (TraceablePeerConnection.ts:736, 1337, 1520-1553) | Removes per-event array churn in rooms with many source updates | low | Checklist item 1: allocations per message on the JS thread are pure waste at 100+ participants; invisible to the wire. |

No packet path exists here; no section 2 technique applies. What breaks first at 10x scale: the per-second stats poll of fact tracking and the SDP string transforms during renegotiation storms, both measured above.

## Tests and fixtures

Upstream reference tests (behavior reference, not ported): `modules/RTC/TraceablePeerConnection.spec.ts` (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.spec.ts, unverified coverage detail). Decision `adapt` carries no port obligation. — blocker: needs the referenced upstream source (not under reference/)

Fixtures that gate our crates (`colibri2/` and focus sets), because risk is high: a client `session-accept` with SIM and FID groups, three rids, and `simulcast_03` (facts 8 to 10); a source-add that reuses an SSRC after source-remove under rewriting (facts 4 and 5); a `transport-info` carrying a changed ufrag for ICE restart (fact 8); and a P2P answer with per-count media directions (fact 7). The bridge must accept all of them (docs/02-media-plane.md#8.4; docs/03-control-plane.md#3 step 11).

## Open questions

1. `getLocalDescription` munges on every read, and `JingleSessionPC` reads it repeatedly during one negotiation (TraceablePeerConnection.ts:2041-2061). Confirm whether double-munging is idempotent for `LocalSdpMunger.transformStreamIdentifiers`; resolve with the `LocalSdpMunger` record and a spec read. blocked: port-time property test: confirm getLocalDescription munging is idempotent under repeated reads
2. `_senderMaxHeights` is keyed by source name and defaults to the highest quality level after renegotiation (TraceablePeerConnection.ts:2681-2691). Confirm the focus re-sends receiver constraints after a bridge switch so the client re-derives heights; resolve with the `QualityController` record. blocked: focus behavior is documented by the SendVideoController/receiver-constraints records (corpus); exact re-send timing needs the M2 replay
3. The legacy non-rewriting remote-track path still exists behind `FeatureFlags.isSsrcRewritingSupported()` (facts 2 and 3). Confirm which server versions advertise `ssrc-rewriting`; resolve with the jicofo and bridge capability records. resolved: the bridge advertises ssrc-rewriting-1 via caps (docs/04 section 8); the legacy path stays behind the feature flag for old servers, as the record states
