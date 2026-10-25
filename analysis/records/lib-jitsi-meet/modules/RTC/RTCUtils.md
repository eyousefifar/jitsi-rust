---
id: lib-jitsi-meet:modules/RTC/RTCUtils.js
repo: lib-jitsi-meet
path: modules/RTC/RTCUtils.js
lang: js
loc: 949
kind: source
priority: 0
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: low
requirements: [R-cl-001, R-cl-002]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/JitsiLocalTrack.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/ScreenObtainer.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.spec.ts]]"
  - "[[lib-jitsi-meet:JitsiTrackError.ts]]"
---
## Purpose

`RTCUtils` is the client's browser media-device facade. It wraps `getUserMedia`, `enumerateDevices`, `setSinkId`, and `MediaStream` teardown behind one singleton API (lib-jitsi-meet:modules/RTC/RTCUtils.js:274-949). It also builds the capture constraints and splits every acquired stream into separate audio and video `MediaStream` objects that become `JitsiLocalTrack`s. It has no wire-facing code; the desktop track it produces later reaches the server only as a `desktop` source in Jingle source signaling (docs/03-control-plane.md#3 step 14).

This is a behavior reference, not a port target (analysis/ANCHOR.md; docs/05-client-integration-rn.md#4 option D).

## In the system

The module exports one singleton (`export default new RTCUtils()`, RTCUtils.js:949) that extends `Listenable` (RTCUtils.js:274-282), so the rest of the library subscribes to its `RTCEvents` emissions. `RTC` is the front door: `createLocalTracks` calls `obtainAudioAndVideoPermissions` (RTC.js:186), and `init` calls `RTCUtils.init` (RTC.js:352). Consumers of the low-level helpers: `JitsiTrack` attaches and detaches rendered streams (JitsiTrack.ts:271-304), `JitsiLocalTrack` creates and replaces its media stream through the same path (JitsiLocalTrack.ts:508, 1117-1135), and `TraceablePeerConnection` filters JVB pseudo-streams with `isUserStreamById` (TraceablePeerConnection.ts:1672, 1848). `init` delegates to `screenObtainer.init` (RTCUtils.js:325).

## Behavior notes

1. The constructor is once-only. `init` applies the audio processing flags (`disableAEC`, `disableNS`, `disableAP`, `disableAGC`, `audioQuality.stereo`) on every call, but the device setup runs once behind `_initOnce` (RTCUtils.js:293-320).
2. `init` enumerates devices, sends one analytics event per device, and emits `DEVICE_LIST_AVAILABLE` (RTCUtils.js:327-335). It then subscribes `devicechange` when supported, else it polls `enumerateDevices` every 3000 ms (`AVAILABLE_DEVICES_POLL_INTERVAL_TIME`, RTCUtils.js:23, 337-347).
3. Audio-output support is probed at module load. The code calls `setSinkId('')` once against the default sink and downgrades the availability flag if the probe rejects; the symbol check alone is not trusted (RTCUtils.js:70-83). `isDeviceChangeAvailable('output')` returns that flag (RTCUtils.js:814-820).
4. `getConstraints` deep-clones the caller constraints or `DEFAULT_CONSTRAINTS` (1280x720 ideal, 15-30 fps; RTCUtils.js:30-47, 110). The `resolution` option overrides width and height as `ideal` only (RTCUtils.js:118-123).
5. Safari workaround: on WebKit-based browsers the code keeps only the `ideal` values of height and width, because min and max constraints break camera start on older macOS (RTCUtils.js:139-150).
6. Mobile cameras get `facingMode` (default `user`) instead of `deviceId` (RTCUtils.js:153-155). Explicit device ids become `{ exact: id }` (RTCUtils.js:151-152, 194-196).
7. Audio constraints come from the disable flags (`autoGainControl`, `echoCancellation`, `noiseSuppression`), plus `channelCount: 2` when stereo is on (RTCUtils.js:160-169). Caller-supplied audio constraints pass a type allow-list, and `channelCount` must be 1 or 2 (RTCUtils.js:171-191).
8. `_getUserMedia` races a caller timeout against the GUM promise. A timeout rejects with `JitsiTrackErrors.TIMEOUT` and marks `timeoutExpired`; the late GUM success or failure is then dropped without a second report (RTCUtils.js:407-464). Both timeout and failure send an rtcstats `GET_USER_MEDIA_ERROR_EVENT` entry (RTCUtils.js:418-424, 446-451).
9. A GUM failure maps to `JitsiTrackError` and updates granted permissions; `PERMISSION_DENIED` clears the flag for the requested devices and emits `PERMISSIONS_CHANGED` (RTCUtils.js:439-461, 568-583).
10. `obtainAudioAndVideoPermissions` runs desktop capture first, then camera and microphone (RTCUtils.js:793-797). The legacy `desktopSharingSourceDevice` option fakes a screen by capturing a named video-input device instead (RTCUtils.js:647-678).
11. Every desktop stream is split into separate audio and video `MediaStream` objects, each with `sourceId`, `sourceType`, and video type `DESKTOP` (RTCUtils.js:694-727). Camera streams split the same way with `VideoType.CAMERA`, and the metadata carries the constraints and the effects array (RTCUtils.js:760-791).
12. On any failure inside the capture chain, the code stops every already-acquired stream before it rethrows, so no half-created track leaks (RTCUtils.js:798-804).
13. Device-change events are deduplicated. `_updateKnownDevices` fires the change path only when the new list differs, compared by JSON-serialized, sorted, joined device fields; the comment names a Chrome 68 bug that fires `devicechange` twice (RTCUtils.js:209-236, 551-560). The change emits `DEVICE_LIST_WILL_CHANGE` before `DEVICE_LIST_CHANGED` so tracks can update real device ids first (RTCUtils.js:532-543).
14. `stopMediaStream` stops each track, calls the legacy `stream.stop` when present, and calls `mediaStream.release()` for react-native-webrtc streams (RTCUtils.js:827-849).
15. `setAudioOutputDevice` runs `setSinkId` on the probe element, caches the id, sets `audioOutputChanged`, and emits `AUDIO_OUTPUT_DEVICE_CHANGED` (RTCUtils.js:867-883). `attachMediaStream` re-applies the sink id on attach only when the user changed the output explicitly (RTCUtils.js:358-379).
16. `isUserStreamById` rejects the `mixedmslabel` and `default` stream ids; `TraceablePeerConnection` uses it to skip JVB pseudo-streams during remote track discovery (RTCUtils.js:943-945; TraceablePeerConnection.ts:1672, 1848).

## Rust design

No port. Capture is a browser and react-native-webrtc capability; docs/05-client-integration-rn.md#5.3 keeps react-native-webrtc as the media engine, and Nitro modules move bytes and parsing only (R-cl-001, R-cl-003). This file therefore belongs to the JS fallback layer that R-cl-002 requires to keep working.

Two contracts matter for our stack:

1. Constraint shape. The GUM constraints of facts 4 to 7 decide what the capture produces (resolution, frame rate, stereo). Our Nitro-era client must keep them, because the sender-side bitrate and simulcast profile of the stock client depend on the captured resolution (docs/02-media-plane.md#4.3).
2. Track lifecycle rule. Fact 12 (stop everything on partial failure) is the behavior our tooling client must copy if we build a Rust headless client; model it as `CaptureBackend::obtain(...) -> Result<Vec<TrackInfo>, Error>` with rollback on error.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10-performance-playbook.md#5): this code touches no per-packet or per-message data path. Its allocations run per device poll (every 3 s on legacy browsers, fact 2) and per capture request. At 10x participant scale this file does not appear in any profile; the server side never sees it. |

## Tests and fixtures

Upstream reference tests (behavior reference, not ported): `modules/RTC/RTCUtils.spec.ts` (lib-jitsi-meet:modules/RTC/RTCUtils.spec.ts, unverified coverage detail). No Rust test ports from this file. No wire fixtures: nothing here reaches the network. The only indirect server-visible artifact is the `desktop` video type of fact 11, which the `JitsiLocalTrack` and source-signaling records already cover (`colibri2/`, `muc/` fixture sets).

## Open questions

1. The `desktopSharingSourceDevice` fake-screen path (fact 10) is a legacy option (RTCUtils.js:596-597). Confirm whether any current config still sets it; resolve by a second pass over `jitsi-meet:config.js` and the React settings code. blocked: config second pass over jitsi-meet config.js for desktopSharingSourceDevice
2. The `effects` array passes through track metadata into `JitsiLocalTrack` (fact 11). How virtual-background effects attach and whether they change renegotiation is out of scope here; resolve with the `JitsiLocalTrack` record. blocked: effects/virtual-background second pass (renegotiation impact)
