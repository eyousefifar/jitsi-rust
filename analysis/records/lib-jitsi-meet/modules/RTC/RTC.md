---
id: lib-jitsi-meet:modules/RTC/RTC.js
repo: lib-jitsi-meet
path: modules/RTC/RTC.js
lang: js
loc: 792
kind: source
priority: 0
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: medium
requirements: [R-cl-002, R-cl-003]
touchpoints: ["colibri websocket JSON", "LastNChangedEvent", "ReceiverVideoConstraints"]
rust_crates: []
perf_items: 1
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/BridgeChannel.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:JitsiMediaDevices.ts]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:modules/connectivity/TrackStreamingStatus.ts]]"
  - "[[lib-jitsi-meet:modules/detection/ActiveDeviceDetector.ts]]"
  - "[[lib-jitsi-meet:modules/qualitycontrol/ReceiveAudioController.ts]]"
---
## Purpose

`RTC` is the client's media-layer hub. It owns the set of `TraceablePeerConnection`s, the list of local tracks, the single `BridgeChannel`, and the pending receiver state (`lastN`, receiver video constraints) that must survive until the channel opens. It also fronts `RTCUtils` for device operations (lib-jitsi-meet:modules/RTC/RTC.js:86-149).

## In the system

`JitsiConference._init` constructs it once and registers the RTC listeners through the event manager (lib-jitsi-meet:JitsiConference.ts:713-716). `JitsiConferenceEventManager.setupRTCListeners` subscribes on its emitter (lib-jitsi-meet:JitsiConferenceEventManager.ts:531-643). `JingleSessionPC` calls `createPeerConnection` and `_removePeerConnection` (RTC.js:376-429). `JitsiConference.leave` calls `closeBridgeChannel` and `destroy` (lib-jitsi-meet:JitsiConference.ts:3006, 3105-3107).

## Behavior notes

1. Two module-level counters mint peer connection ids and local track ids (`peerConnectionIdCounter`, `rtcTrackIdCounter`), both incremented with a safe wraparound helper (lib-jitsi-meet:modules/RTC/RTC.js:24-31, 65, 393).
2. `initializeBridgeChannel` stores the channel and an on-open listener. On every channel open it replays the cached `ReceiverVideoConstraints` and the pending `lastN` (when set and not -1), each wrapped in try/catch that logs and continues (lib-jitsi-meet:modules/RTC/RTC.js:198-227). This resolves how `BridgeChannel._send` throws surface: senders here either replay after open, silently drop, or throw to the API caller.
3. `setReceiverVideoConstraints` deduplicates with a deep `isEqual`, stores a deep clone, and sends only when a channel is open (lib-jitsi-meet:modules/RTC/RTC.js:304-314).
4. `setLastN` deduplicates by value, stores the value, sends when open, and emits `LASTN_VALUE_CHANGED` regardless of channel state (lib-jitsi-meet:modules/RTC/RTC.js:755-763).
5. `onCallEnded` closes the channel only in websocket mode; the data channel dies with the peer connection (lib-jitsi-meet:modules/RTC/RTC.js:273-287).
6. `_onForwardedSourcesChanged` diffs the old and new forwarded lists into leaving and entering sets and emits them with a timestamp (lib-jitsi-meet:modules/RTC/RTC.js:247-267). `isInForwardedSources` returns true whenever the list was never received, so an absent `ForwardedSources` message means "everything forwarded" (lib-jitsi-meet:modules/RTC/RTC.js:772-775).
7. `createPeerConnection` forces `bundlePolicy: 'max-bundle'`, optionally sets `encodedInsertableStreams` for E2EE and `iceTransportPolicy: 'relay'` for forced TURN (lib-jitsi-meet:modules/RTC/RTC.js:376-391).
8. Mute helpers partition local tracks: `setAudioMute` mutes all audio; `setVideoMute` mutes only camera tracks; `setDesktopMute` mutes only desktop tracks (lib-jitsi-meet:modules/RTC/RTC.js:528-566).
9. `setAudioLevel` resolves the track by SSRC on the given peer connection, rejects non-audio tracks, and warns when the local flag disagrees (lib-jitsi-meet:modules/RTC/RTC.js:695-710).
10. `sendChannelMessage` throws when no channel exists, while `sendEndpointStatsMessage` and `sendReceiverAudioSubscriptionMessage` silently drop when closed or missing (lib-jitsi-meet:modules/RTC/RTC.js:720-747). Inconsistent by design: endpoint messages are user-visible, stats are lossy.
11. Audio output device changes apply to every remote audio track; local tracks handle the same event themselves (lib-jitsi-meet:modules/RTC/RTC.js:136-148, 785-791).

## Rust design

No port. Behavior reference for the client workstream. When the Nitro `stats` module and a future native media layer land, this object maps to a `RtcHub` struct holding `HashMap<u32, PeerConnection>`, `Vec<LocalTrack>`, `Option<ColibriChannel>`, and the two pending receiver values. The replay-on-open behavior of fact 2 becomes a `pending: Vec<OutboundMessage>` queue drained on channel open, which removes the try/catch logging path. Keep the "absent list means all forwarded" default of fact 6; the UI uses it before the first `ForwardedSources` arrives.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| Replace the `isEqual` deep compare and `cloneDeep` on every receiver-constraint update (lib-jitsi-meet:modules/RTC/RTC.js:305-309) with a typed struct compare in native | Removes a full object walk per UI-driven constraint change | low | Checklist item 1: constraint updates fire on every layout or filmstrip change; the deep clone allocates a fresh tree each time. |

No section 2 technique applies: this file holds no media bytes. What breaks first at 10x scale: `getRemoteTracks` concatenates arrays across all peer connections per call (RTC.js:510-522); callers in the audio-output path iterate it per device change only, so cost stays bounded.

## Tests and fixtures

No dedicated upstream spec (unverified). The behaviors that gate a reimplementation are the channel-open replay (fact 2), the forwarded-sources default (fact 6), and the mute partitioning (fact 8). Cover them with unit tests against a mock channel; reuse the `colibri-ws/` fixtures from [BridgeChannel.md](BridgeChannel.md).

## Open questions

none.
