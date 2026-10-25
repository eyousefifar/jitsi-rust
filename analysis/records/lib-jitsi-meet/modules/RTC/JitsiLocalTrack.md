---
id: lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts
repo: lib-jitsi-meet
path: modules/RTC/JitsiLocalTrack.ts
lang: ts
loc: 1169
kind: source
priority: 0
target: client
subsystem: client.tracks
status: done
decision: adapt
risk: medium
requirements: [R-cl-003]
touchpoints: ["jitsi-participant-metadata presence", "SourceVideoTypeMessage"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/JitsiTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
  - "[[lib-jitsi-meet:modules/RTC/TPCUtils.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/detection/TrackVADEmitter.ts]]"
---
## Purpose

`JitsiLocalTrack` wraps one captured `MediaStreamTrack` and owns its sender-side lifecycle: mute semantics per platform, effect (virtual background, noise suppression) stream swapping, cached capture constraints for unmute, the signaling identity (`_sourceName`, `_ssrc`), and device-disconnect detection. It is the client half of the source-signaling API surface (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:82-107).

## In the system

`RTC._createLocalTracks` constructs it with an `rtcId` from the module counter (lib-jitsi-meet:modules/RTC/RTC.js:48-81). `JitsiConference.addTrack` and `replaceTrack` attach it to the conference and mint the source name (lib-jitsi-meet:JitsiConference.ts:1108-1132, 3550-3559). `JingleSessionPC` reads it for sender management and calls `setSsrc` after the local description is processed (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:1005-1013; JingleSessionPC call sites unverified). Focus mute requests reach it through `RTC.setAudioMute`/`setVideoMute`/`setDesktopMute` (lib-jitsi-meet:modules/RTC/RTC.js:528-566).

## Behavior notes

1. Mute operations serialize through a promise chain (`_prevSetMuted`), so rapid mute or unmute calls resolve in order (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:401-407).
2. `_setMuted` no-ops when the state matches, except for desktop tracks, which always re-run so the remove-as-mute path re-executes (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:435-438).
3. Two mute strategies. Enable-mute sets `track.enabled = false`. Remove-as-mute removes the track from the peer connections, stops the stream, and nulls it; unmute re-runs `getUserMedia` with the cached constraints, re-attaches containers, and re-adds the track to the conference as an unmute (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:449-541). React Native uses remove-as-mute only for desktop tracks, because `track.enabled` does not stop screen capture there (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:449-452; lib-jitsi-meet:JitsiConference.ts:1028-1031).
4. Muted state derivation: a null stream means muted; an inactive video track means muted; an effect with its own `isMuted` wins; otherwise `!track.enabled` (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:831-846).
5. Every completed mute transition sends presence through `conference._setTrackMuteStatus`, emits an RTCStats entry, sends the bridge `SourceVideoTypeMessage` for video, and emits `TRACK_MUTE_CHANGED` (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:544-554).
6. Desktop tracks are deliberately kept in the conference when muted in multi-stream mode, so stopping screenshare does not signal `source-remove` and restarting reuses the same sender and SSRC (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:454-458).
7. Camera constraints are cached at construction with browser fallbacks: Safari and Firefox fingerprint resistance return empty constraint objects, so the code rebuilds from `getSettings()` and then from the original `getUserMedia` constraints (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:181-207).
8. Device disconnect: `_onDeviceListWillChange` matches the track label against the device list and sets `_trackEnded` when the device vanished or `readyState` is unsupported (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:265-287, 565-586). `isEnded` trusts only `_trackEnded` for muted video because `readyState` reads `ended` while muted (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:807-815).
9. Effects: `setEffect` removes the track from the pc, swaps the stream, and re-adds it, so the sender keeps its place; a muted video track defers the swap until unmute (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:930-992). `stopStream` stops the effect first so its pipeline does not outlive the device stream (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:1020-1039).
10. `applyConstraints` (audio only) tears down analyser and pc membership, re-captures with the merged constraints, falls back to the initial settings on failure, restores mute, and re-adds (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:1065-1168).
11. Audio-send health: `onByteSentStatsReceived` sets `_hasSentData` on any positive byte count and raises `NO_BYTES_SENT` analytics once, 3 s after the connection is up (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:895-912).
12. Camera switch uses the react-native-webrtc `_switchCamera` extension when present, because re-opening the camera on Android and iOS is slow or freezes (lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts:621-642).

## Rust design

No port. Behavior reference for the sender-side API our apps use and for a future Rust headless publisher. The state machine worth mirroring: `MuteStrategy { Enable, RemoveAndRecapture }` selected by platform and video type (facts 2-3, 6), a serialized mute queue (fact 1), and `CachedConstraints` for unmute (fact 7). The identity pair `(sourceName, ssrc)` is what the server sees in source signaling; keep the invariant that a track keeps its source name across `replaceTrack` (lib-jitsi-meet:JitsiConference.ts:3550-3559). For Nitro, the media-device module owns capture and exposes mute, constraints, and effects as native calls (docs/05-client-integration-rn.md#5.3).

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Keep the enable-mute path for camera on React Native if the platform ever supports it natively; the remove-as-mute path costs a full recapture per mute toggle (facts 3, 12) | One `getUserMedia` round trip saved per unmute | high | Checklist items 4-5: recapture is a device syscall storm and visible as a thumbnail flash. Upstream chose remove-as-mute because `enabled` does not stop desktop capture; changing this is observable in source signaling only if the strategy changes to remove-as-mute for camera too, which upstream avoids. Keep upstream behavior; treat as a native-capture quality lever, not a wire change. |

No other technique applies: the hot paths here are device operations, not per-packet work. What breaks first at 10x scale: repeated unmute cycles recapture devices serially through the promise queue (fact 1), so queue latency grows with concurrent track operations.

## Tests and fixtures

Upstream reference tests live in the jitsi-meet app and react-native tests, not in this repo (unverified). Unit-testable without devices: the mute-state derivation of fact 4 with a fake track, the serialized queue of fact 1, and the desktop no-op rule of fact 2. No wire fixtures; the mute transition is observable through the presence fixtures of [JitsiConference.md](JitsiConference.md).

## Open questions

1. Where exactly `setSsrc` is called in `JingleSessionPC` (local description processing) and whether it is called per simulcast layer or only for the primary SSRC. Resolve with the `JingleSessionPC.ts` record. resolved: see analysis/records/lib-jitsi-meet/modules/xmpp/JingleSessionPC.md (corpus complete)
