---
id: lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts
repo: lib-jitsi-meet
path: modules/xmpp/SignalingLayerImpl.ts
lang: ts
loc: 455
kind: source
priority: 0
target: client
subsystem: client.signaling
status: done
decision: adapt
risk: medium
requirements: [R-cl-001, R-cl-003]
touchpoints: ["MUC presence", "jitsi-participant-metadata presence SourceInfo", "ssrc-info owner", "source-name signaling", "jitsi_participant_codecList presence"]
rust_crates: []
perf_items: 2
tests_to_port: []
fixtures_needed: ["muc/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/MockClasses.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/MockClasses.ts]]"
  - "[[lib-jitsi-meet:service/RTC/SignalingLayer.ts]]"
  - "[[lib-jitsi-meet:modules/flags/FeatureFlags.ts]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/AudioMutedExtension.java]]"
  - "[[jicofo:jicofo-common/src/main/kotlin/org/jitsi/jicofo/xmpp/muc/ChatRoomMemberImpl.kt]]"
  - "[[jitsi-xmpp-extensions:src/main/java/org/jitsi/xmpp/extensions/jitsimeet/VideoMutedExtension.java]]"
  - "[[jitsi-xmpp-extensions:src/main/kotlin/org/jitsi/xmpp/extensions/jitsimeet/JitsiParticipantCodecList.kt]]"
  - "[[lib-jitsi-meet:modules/proxyconnection/CustomSignalingLayer.ts]]"

  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts]]"
---
## Purpose

XMPP implementation of the `SignalingLayer` interface. It is the SSRC-to-owner lookup and the mute/videoType state store that the media layer consults per remote track. Two state planes: `_ssrcOwners` fed from Jingle (`ssrc-info` owners and bridge source maps), and `_localSourceState`/`_remoteSourceState` fed from MUC presence `SourceInfo` JSON (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts:29-51).

## In the system

`JitsiConference` constructs one instance per conference and shares it with every peer connection and Jingle session (lib-jitsi-meet:JitsiConference.ts:448, 658; lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts:792-796). `TraceablePeerConnection` reads it per remote track creation: `getSSRCOwner`, `getTrackSourceName`, `getPeerMediaInfo` (lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts:1724-1741). `JitsiConference.onMemberLeft` calls `updateSsrcOwnersOnLeave` (lib-jitsi-meet:JitsiConference.ts:4036). Local mute and videoType are written by `JitsiConference._setTrackMuteStatus` and video-type paths (lib-jitsi-meet:JitsiConference.ts:1144, 2714-2718), which trigger presence sends. `setChatRoom` binds and unbinds the presence listeners at join and leave (SignalingLayerImpl.ts:352-372).

## Behavior notes

1. Presence listeners are dual-mode. Legacy `audiomuted`/`videomuted`/`videoType` nodes emit `PEER_MUTED_CHANGED`/`PEER_VIDEO_TYPE_CHANGED` only when the sender does NOT advertise `SourceInfo`; this keeps interop with old mobile clients and jigasi (SignalingLayerImpl.ts:96-139).
2. The `SourceInfo` handler parses the presence value as JSON and validates ownership twice: the source name must encode the sender's own endpoint id (`getEndpointIdFromSourceName`), and an already-negotiated owner in `_ssrcOwners` must match the sender; both failures are skipped with a warning, never trusted (SignalingLayerImpl.ts:142-172).
3. Per source it diffs muted and videoType (default `camera` for video, `undefined` for audio), emits `SOURCE_MUTED_CHANGED`/`SOURCE_VIDEO_TYPE_CHANGED` only when the endpoint sends SourceInfo and the source is not local, and emits `SOURCE_UPDATED` when SSRC rewriting is supported (SignalingLayerImpl.ts:174-211).
4. Source names absent from an endpoint's new SourceInfo set are deleted from that endpoint's state; a member-left deletes the whole endpoint state (SignalingLayerImpl.ts:214-231).
5. `getPeerMediaInfo(owner, mediaType, sourceName?)` falls back to legacy room media presence when the endpoint sends no SourceInfo; with a source name it returns `_remoteSourceState`; without one it defaults to `muted: true` plus `codecList`/`codecType` parsed from `jitsi_participant_codecList`/`jitsi_participant_codecType` presence nodes (SignalingLayerImpl.ts:265-305).
6. `setSSRCOwner` requires a numeric SSRC (TypeError otherwise), logs a reassignment warning on owner or source-name change, and overwrites the map entry. The comment notes the instance is shared across `JingleSessionPC` sessions, so cross-session conflicts are possible by design (SignalingLayerImpl.ts:377-399).
7. Local state writes (`setTrackMuteStatus`, `setTrackVideoType`) update `_localSourceState`, then serialize the whole local state back into presence via `addOrReplaceInPresence('SourceInfo', JSON)`; `camera` videoType is stored as `undefined` so the default is not signaled (SignalingLayerImpl.ts:79-87, 404-435).
8. `updateSsrcOwnersOnLeave(id)` scans `_ssrcOwners` for the endpoint and bulk-deletes its SSRCs (SignalingLayerImpl.ts:440-454). `removeSSRCOwners` is the direct delete used by source-remove (SignalingLayerImpl.ts:338-346).
9. `_doesEndpointSendNewSourceInfo` scans the endpoint's last stored presence for a `SourceInfo` node; it runs on every legacy node delivery and every `getPeerMediaInfo` (SignalingLayerImpl.ts:241-245).

## Rust design

No port. Server obligations: the focus and bridge must keep `ssrc-info` owners (Jingle) and bridge source-map owners (bridge channel) consistent with what this layer trusts; the presence `SourceInfo` JSON shape and the source-name grammar `{endpointId}-a{N|-f{N}}/{mediaType}` are wire contracts (see service/RTC/SignalingLayer.ts helpers, unverified grammar detail in this pass). For a Rust headless test client: `SignalingLayer { ssrc_owners: HashMap<u32, (EndpointId, SourceName)>, remote: HashMap<EndpointId, HashMap<SourceName, SourceInfo>>, local: HashMap<SourceName, SourceInfo> }` with the fact 2 ownership validation as a gate on all remote writes ([R-cl-003]).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Maintain the sourceName-to-owner index of fact 2 incrementally on `setSSRCOwner`/`removeSSRCOwners` instead of rebuilding a Map from all `_ssrcOwners` values on every SourceInfo presence (SignalingLayerImpl.ts:148-152) | Removes an O(total sources) rebuild per presence from any participant | low | Checklist item 5: at 100 endpoints with per-endpoint sources, one mute toggle rebuilds thousands of map entries. Invisible to the wire. |
| Cache the `SourceInfo`-advertised flag per endpoint, invalidated on presence replacement and member-left, instead of the per-call presence scan of fact 9 (SignalingLayerImpl.ts:241-245) | Removes a linear node scan from every legacy presence node and media-info lookup | low | Checklist items 1 and 3: the scan runs inside the presence hot path on every join burst. |

Neither applies to the server; both are client-side Nitro-era notes. What breaks first at 10x scale: presence fan-out itself, not this store.

## Tests and fixtures

`SignalingLayerImpl.spec.ts` exists upstream (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts, unverified coverage detail; behavior reference, nothing ported). Required fixtures, `muc/` set: a presence with `SourceInfo` JSON for two sources; a SourceInfo payload claiming a source owned by another endpoint (must be dropped, fact 2); a legacy endpoint presence with only `audiomuted`; a member-left presence. These gate the focus presence relay and our own client-conformance tests.

## Open questions

1. The exact source-name grammar in `getEndpointIdFromSourceName` (service/RTC/SignalingLayer.ts): confirm the audio/video suffix pattern, since the SourceInfo ownership check depends on it. Resolve with a second pass on that file.
2. Whether jigasi still sends only legacy nodes in current releases (the interop branch of fact 1). Resolve by observing a stock session; unverified here.
