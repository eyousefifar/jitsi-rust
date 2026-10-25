---
id: lib-jitsi-meet:modules/RTC/ScreenObtainer.ts
repo: lib-jitsi-meet
path: modules/RTC/ScreenObtainer.ts
lang: ts
loc: 453
kind: source
priority: 0
target: client
subsystem: client.rtc
status: done
decision: adapt
risk: low
requirements: [R-cl-001, R-cl-002]
touchpoints: ["colibri websocket JSON", "VideoTypeMessage"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/RTC/RTCUtils.js]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

`ScreenObtainer` obtains desktop capture streams across browsers. It picks one `obtainStream` implementation at construction (`getDisplayMedia`, a React Native variant, or none), builds the `getDisplayMedia` constraints with per-engine-version options, maps capture errors to `JitsiTrackError`s, and sets the track `contentHint` (lib-jitsi-meet:modules/RTC/ScreenObtainer.ts:130-451). It also exports `SS_DEFAULT_FRAME_RATE = 5`, the threshold that splits low-fps from high-fps desktop sharing across the whole library.

This is a behavior reference, not a port target (analysis/ANCHOR.md; docs/05-client-integration-rn.md#4 option D).

## In the system

The module exports one singleton (ScreenObtainer.ts:453). `RTCUtils` is the only caller of `init`, `obtainStream`, `isSupported`, and `setDesktopSharingFrameRate` (RTCUtils.js:325, 476-491, 855-857, 891-893). The exported constant has three consumers outside this file: `JitsiConference` uses it to send `desktop-high-fps` instead of `desktop` on the bridge channel (JitsiConference.ts:2585-2593; docs/02-media-plane.md#7 `VideoTypeMessage`), `TraceablePeerConnection` uses it for an SDP decision (`lowFps`, TraceablePeerConnection.ts:2276), and `JingleSessionPC` imports it (JingleSessionPC.ts:20). The capture fps therefore reaches the server through the video type message and through the sender constraints the bridge applies.

## Behavior notes

1. The obtain method is chosen once in the constructor: React Native with `getDisplayMedia` gets the RN variant, browsers with `getDisplayMedia` get the standard path, everything else logs "not supported" and sets null (ScreenObtainer.ts:168-179). `isSupported()` is `obtainStream !== null` (ScreenObtainer.ts:433-435).
2. `init` only stores options and warns when unsupported; `RTCUtils.init` calls it (ScreenObtainer.ts:153-159).
3. `SS_DEFAULT_FRAME_RATE` is 5 (ScreenObtainer.ts:125). `setDesktopSharingFrameRate(maxFps)` stores `{ max: maxFps, min: 5 }` (ScreenObtainer.ts:443-450).
4. Desktop audio constraints: stereo mode enables AGC, echo cancellation, and noise suppression with `channelCount: 2`; otherwise the default is a plain boolean (ScreenObtainer.ts:202-211). Chromium above engine 141 and outside Electron adds `restrictOwnAudio: true`; Chromium above 136 without `restrictOwnAudio` forces echo cancellation for non-stereo audio (ScreenObtainer.ts:194-200, 213-221).
5. The `min` frame-rate constraint is deleted from the `getDisplayMedia` call because no browser supports it there; it fails with "invalid constraints" (ScreenObtainer.ts:260-262).
6. Chromium gates each optional capability by engine version: `preferCurrentTab` above 93, `systemAudio: 'include'` above 104, `surfaceSwitching` above 106, `video.displaySurface` above 106, `selfBrowserSurface: 'exclude'` above 111; defaults come from `screenShareSettings` (ScreenObtainer.ts:264-283). Safari gets only `displaySurface` (ScreenObtainer.ts:295-297).
7. Low-fps workaround: when max fps is at most 5, Chromium capture gets bogus `height: 99999, width: 99999` constraints to avoid the capture-scaling frame-rate restriction (chromium bug 1056311; ScreenObtainer.ts:288-291).
8. Post-capture on Chromium: the track gets `applyConstraints({ frameRate: { min } })` so the 0 Hz capture mode cannot kick in (webrtc issue 15539; ScreenObtainer.ts:316-346). Test mode may also pin height and width from `resolution` (ScreenObtainer.ts:332-338).
9. The success result carries `sourceId` from the track's `deviceId` setting, or `stream.id` as fallback; remote-control uses the source id to identify the shared display (ScreenObtainer.ts:348-356).
10. Error mapping: `NOT_SUPPORTED_ERR` maps to `SCREENSHARING_NOT_SUPPORTED_ERROR` (Electron without a permissions handler), "denied by system" maps to `PERMISSION_DENIED` (the only difference from a user cancel on Chrome), `NotReadableError` maps to `SCREENSHARING_GENERIC_ERROR`, and everything else maps to `SCREENSHARING_USER_CANCELED` (ScreenObtainer.ts:358-383).
11. The React Native variant requests `{ video: true }` only, with no audio, and maps every failure to `SCREENSHARING_USER_CANCELED` (ScreenObtainer.ts:393-408). RN screen share needs the platform broadcast extension (docs/05-client-integration-rn.md#6).
12. `setContentHint` sets `motion` when max fps is above 5, else `detail`, which tells the encoder to prefer frame rate or frame detail (ScreenObtainer.ts:416-426).

## Rust design

No port. Capture is a platform browser and react-native-webrtc capability; this file stays JavaScript under the stock client stack (R-cl-001, R-cl-002). For a Rust headless test client, mirror only the contract: `obtain_screen(options) -> Result<ScreenStream, ScreenError>` with the four error kinds of fact 10, because the React UI reacts to those error names.

Server-visible contract to honor: the fps threshold of fact 3 and fact 12 decides `desktop` versus `desktop-high-fps` on the bridge channel and the `contentHint`-driven encoding. Our bridge must treat `desktop-high-fps` senders as long-GOP, high-fps sources (docs/10-performance-playbook.md#4 M3), and must not depend on the 9999x9999 capture hack, which is client-local.

## Performance opportunities

| Idea | Expected gain | Risk | First-principles reason |
|---|---|---|---|
| none applies | - | - | Checklist (docs/10-performance-playbook.md#5): this code runs once per screenshare start. It touches no per-packet or per-message path. The fps hacks of facts 7 and 8 are capture-quality workarounds, not allocation or copy costs. No section 2, 3, or 4 technique applies. |

## Tests and fixtures

Upstream reference tests: none found for this file in `lib-jitsi-meet` (unverified; only consumers are covered indirectly through `RTCUtils.spec.ts`). Decision `adapt` carries no port obligation.

Fixture on our side: a `VideoTypeMessage` with `desktop-high-fps` captured from a client that shares above 5 fps, for the bridge fixture set (`colibri2/`), because the bridge consumes it (docs/02-media-plane.md#7).

## Open questions

1. `resolution` in track constraints is enabled only under `testing.testMode` and may crash Chromium on window resize (ScreenObtainer.ts:332-338). Confirm no production path sets it; resolve by grepping `jitsi-meet:config.js` for `desktopSharingResolution`. blocked: config audit: confirm no production path sets testing.testMode (deployment-config second pass)
2. The engine-version gates of fact 6 go up to Chromium 111 (ScreenObtainer.ts:264-283). Confirm the current libwebrtc M155 build in react-native-webrtc maps to the RN variant path, which uses none of these gates (docs/05-client-integration-rn.md#2). Resolve with the client workstream at RN integration time. blocked: runtime verification against the react-native-webrtc M155 build
