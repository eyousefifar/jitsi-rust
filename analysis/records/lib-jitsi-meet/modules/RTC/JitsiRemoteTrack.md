---
id: lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts
repo: lib-jitsi-meet
path: modules/RTC/JitsiRemoteTrack.ts
lang: ts
loc: 548
kind: source
priority: 0
target: client
subsystem: client.tracks
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["ForwardedSources", "SourceInfo presence"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/JitsiTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RemoteAudioWedgeDetector.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:JitsiParticipant.ts]]"
  - "[[lib-jitsi-meet:JitsiTrackEvents.ts]]"
  - "[[lib-jitsi-meet:modules/litemode/LiteModeContext.ts]]"
---
## Purpose

`JitsiRemoteTrack` is the client-side view of one source received from the bridge or a P2P peer. It carries the receiver identity tuple (owner endpoint id, source name, SSRC), the signaled mute state, the P2P flag, and the lazy `TrackStreamingStatus` machine that reports active, interrupted, inactive, or restoring (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:34-54, 284-326).

## In the system

`TraceablePeerConnection` constructs remote tracks from the remote description and SSRC map (call site in lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts, unverified). `JitsiConference.onRemoteTrackAdded` registers the mute and audio-level relays and pushes the track into the participant (lib-jitsi-meet:JitsiConference.ts:4198-4240). The SSRC-remap path calls `setOwner` and `setSourceName` when a track moves to a new source (lib-jitsi-meet:JitsiConferenceEventManager.ts:198-208; lib-jitsi-meet:JitsiConference.ts:4043-4051). `TrackStreamingStatusImpl` drives `_setTrackStreamingStatus` and the forwarded-sources timestamps (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:286-315, 394-424).

## Behavior notes

1. Identity invariants: the SSRC must be a number at construction (TypeError otherwise), and `getParticipantId` returns `ownerEndpointId`, which equals the colibri endpoint id (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:97-102, 481-483).
2. Mute state is signaled state, not transport state: `setMute` stores the value, mirrors it onto `stream.muted`, and emits `TRACK_MUTE_CHANGED`; `isMuted` returns the stored flag (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:446-473). `_hasBeenMuted` latches any true for TTFM analytics (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:124-126, 451-453).
3. Browser-level `onmute` and `onunmute` events are separate from signaled mute: they emit `REMOTE_TRACK_MUTE` and `REMOTE_TRACK_UNMUTE` on the RTC emitter, and desktop tracks ignore browser mute events because Chromium stops sending frames on unchanged screen content (0 Hz capture) (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:193-219).
4. `TrackStreamingStatus` is created lazily on the first `TRACK_STREAMING_STATUS_CHANGED` listener and disposed when the last one leaves (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:157-184). Its constructor takes tuning timeouts from private config keys (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:296-301). On init it immediately re-emits the current status when video is not frozen, fixing a black-tile race for screenshare (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:305-314).
5. `_enteredForwardedSourcesTimestamp` records when the source entered the bridge's forwarded set; the streaming-status implementation uses it to time the interrupted transition (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:39-45, 402-424).
6. `_setVideoType` updates the type and emits `TRACK_VIDEOTYPE_CHANGED` only on change (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:380-386).
7. TTFM (time to first media) is measured once per media type per page via module-level flags; `canplay` on the first attached container computes `ttfm` by subtracting the session-initiate-to-MUC-join span and the GUM duration (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:18-19, 224-261, 358-372).

## Rust design

No port. Behavior reference. The receiver identity tuple `(ownerEndpointId, sourceName, ssrc)` and the mutability of owner plus source name under SSRC rewriting are the parts a Rust client model must keep. Model as `RemoteSource { owner: EndpointId, source: SourceName, ssrc: u32, muted: bool, p2p: bool }` with explicit `remap(owner, source)` used by the `VideoSourcesMap` handler. The streaming-status machine (fact 4) is a timer-based FSM whose timeouts are config-tunable; port it as its own struct if a Rust client renders availability, with the black-tile fix of fact 4 preserved.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Fold the streaming-status timers into the Nitro `stats` module ring (docs/10-performance-playbook.md#3 C5) so per-track timers do not wake the JS thread | Fewer JS timers per remote track at 100+ endpoints | low | Checklist item 3: each track runs its own timeout machinery today (lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:286-315); one native timer wheel per conference replaces N JS timers. |

No other technique applies. What breaks first at 10x scale: one `TrackStreamingStatusImpl` per track with timers each; the module-level TTFM flags (fact 7) are page-global and harmless.

## Tests and fixtures

No dedicated upstream spec (unverified). Testable without WebRTC: the lazy init and dispose of the streaming status (fact 4) with a fake emitter, and the desktop mute-ignore rule of fact 3. Fixture needs flow from `TrackStreamingStatusImpl.ts`, not this file.

## Open questions

1. The exact timeout defaults and state transitions of `TrackStreamingStatusImpl` (`DEFAULT_RESTORING_TIMEOUT` referenced at lib-jitsi-meet:modules/RTC/JitsiRemoteTrack.ts:43). Resolve with the `TrackStreamingStatusImpl.ts` record. blocked: waiting on the lib-jitsi-meet/modules/RTC/TrackStreamingStatusImpl.md record (corpus gap)
