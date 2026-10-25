---
id: lib-jitsi-meet:modules/RTC/JitsiTrack.ts
repo: lib-jitsi-meet
path: modules/RTC/JitsiTrack.ts
lang: ts
loc: 576
kind: source
priority: 0
target: client
subsystem: client.tracks
status: done
decision: adapt
risk: low
requirements: [R-cl-003, R-cl-004]
touchpoints: []
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiTrackEvents.ts]]"
---
## Purpose

`JitsiTrack` is the abstract base class for local and remote tracks. It wraps one WebRTC `MediaStream` plus `MediaStreamTrack`, holds the rendering container list, the audio level, and the media type, and defines the virtual surface (`isMuted`, `isLocal`, `getSourceName`, `getSsrc`) that subclasses fill in (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:50-64, 349-361, 462-489).

## In the system

`JitsiLocalTrack` and `JitsiRemoteTrack` extend it. `RTC` builds local tracks through `_createLocalTracks` (lib-jitsi-meet:modules/RTC/RTC.js:48-81). The UI calls `attach` and `detach` per container. `RTC.setAudioLevel` and the statistics module call `setAudioLevel` per stats interval (lib-jitsi-meet:modules/RTC/RTC.js:695-710).

## Behavior notes

1. Handler plumbing: the class maps three logical handler types (`track_ended`, `track_mute`, `track_unmute`) to `onended`/`onmute`/`onunmute` properties and re-binds them when the stream object is replaced (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:24-28, 175-194, 226-243).
2. Stream end detection is browser-specific: Firefox and WebKit fire `onended` on the track; Chromium fires `oninactive` on the stream (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:129-135).
3. `attach` pushes the container and delegates to `RTCUtils.attachMediaStream`; `detach` removes one or all containers and nulls the stream on them (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:266-308). `dispose` detaches all containers and removes listeners once (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:315-328).
4. Width and height are normalized to landscape: `getHeight` is `min(width, height)` and `getWidth` is `max(width, height)` from the track settings (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:425-434).
5. `setAudioLevel` emits `TRACK_AUDIO_LEVEL_CHANGED` only on change. When the browser supports receiver stats and the remote track is muted, the level is forced to 0 (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:499-515). When a local track reports a steady 0 while the WebRTC track is not muted, it emits `NO_AUDIO_INPUT` (the LocalStatsCollector reports 0.008 for muted mics and 0 for no input) (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:517-526).
6. `setAudioOutput` applies `setSinkId` to every attached container with `Promise.allSettled`, emits `TRACK_AUDIO_OUTPUT_CHANGED` only when at least one container succeeded, and rejects video tracks immediately (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:536-566).
7. Base-class virtuals return defaults: `isLocal()` false, `isMuted()` false, `getSourceName()` undefined, `getSsrc()` undefined (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:349-361, 462-489). Subclasses override all of them.

## Rust design

No port. Behavior reference. The Nitro render design (docs/05-client-integration-rn.md#5.3, docs/10-performance-playbook.md#3 C3, C4) replaces `attach`/`detach` with platform surfaces: the container list becomes a native texture handle registry with a `drop-if-unconsumed` double buffer. The parts worth mirroring exactly in any Rust client model: the landscape normalization of fact 4 (the UI scales thumbnails with it), the muted-forces-zero audio rule of fact 5 (dominant speaker logic depends on it), and the at-least-one-sink rule of fact 6.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Move per-frame render into the native texture pipeline (docs/10-performance-playbook.md#3 C4); the JS `attach` path runs once per container, so the JS side stays | Zero per-frame JS work; one copy fewer per frame | medium | Checklist item 2: today libwebrtc renders natively already, so the JS layer is not on the frame path; this matters only if a Rust client renders frames itself. |

No other technique applies. What breaks first at 10x scale: `containers` grows without dedup in `attach` (lib-jitsi-meet:modules/RTC/JitsiTrack.ts:273); repeated attach of the same element leaks entries, a known tolerance of the upstream code.

## Tests and fixtures

No upstream spec for this base class beyond `JitsiTrackEvents.spec.ts` constants (unverified). Unit-test the audio-level rules of fact 5 with a fake track; they are the only state machine here. No fixtures.

## Open questions

1. Whether any caller relies on `attach` being called twice with the same container (duplicate entry in `containers`). Resolve with the `jitsi-meet` UI worklist records, not this repo. resolved: see analysis/records/lib-jitsi-meet/JitsiConferenceEventManager.md (corpus complete)
