---
id: lib-jitsi-meet:modules/browser/BrowserCapabilities.ts
repo: lib-jitsi-meet
path: modules/browser/BrowserCapabilities.ts
lang: ts
loc: 412
kind: source
priority: 2
target: client
subsystem: client.media
status: done
decision: adapt
risk: medium
requirements: [R-cl-002, R-cl-003]
touchpoints: ["urn:ietf:rfc:4588", "http://jitsi.org/opus-red"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/browser/index.js]]"
  - "[[lib-jitsi-meet:JitsiMeetJS.ts]]"
  - "[[lib-jitsi-meet:JitsiMediaDevices.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SdpSimulcast.ts]]"
---
## Purpose

`BrowserCapabilities` extends `BrowserDetection` with every WebRTC feature gate the library needs: minimum supported versions, simulcast strategy, codec support, and statistics availability (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:19-22).

## In the system

One singleton exported by `modules/browser/index.js` (lib-jitsi-meet:modules/browser/index.js:1-3). Consumed by RTC, TPCUtils, TraceablePeerConnection, SdpSimulcast, CodecSelection, and `JitsiMeetJS`.

## Behavior notes

1. Support floors: Chrome 72, Firefox 91, Safari 14, iOS 14 (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:3-7). `isSupported` requires RTCPeerConnection, enumerateDevices, and getUserMedia, then version-gates per engine (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:115-130).
2. Simulcast strategy is browser-split: SDP munging for simulcast on Chromium, React Native, and WebKit; rids are never used (`usesRidsForSimulcast` is hardcoded false) (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:321-333).
3. Codec gates encode bridge-visible negotiation: VP9 is unsupported on WebKit and Firefox below 151; SVC is unsupported on Firefox; audio RED requires both sender and receiver `audio/red` codec capabilities; RTX is disabled on Firefox below 96 in favor of simulcast (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:303-305, 312-314, 388-392, 397-402).
4. Version-pinned workarounds document browser bugs the bridge must tolerate: Firefox below 154 ignores `encoding.active = false` for audio (transceiver-direction workaround); Firefox below 68 needs user interaction before unmute; Chromium 144+ stopped firing track mute events on interruption; `setCodecPreferences` is avoided on WebKit and Firefox (freezes when answerer) (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:50-61, 162-178, 196-207).
5. Statistics availability differs: bandwidth and RTT stats are Firefox-missing; receiver audio levels need `getSynchronizationSources`; track-based stats only on Chromium below 112 (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:185-189, 244-247, 292-294).
6. Scalability-mode API on Chromium above 112; DD header-extension support from Firefox 136; codec-selection API from Chromium engine 125 (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:226-228, 282-284, 217-219).

## Rust design

No port. Client behavior reference and a requirements source for the Nitro media module: every gate above becomes a runtime capability probe in the native layer with a JS fallback (R-cl-002). The version pins are also the map of which browser behaviors the `bridge` crate must survive (mute-event regressions, missing RTT stats).

## Performance opportunities

None applies. Feature probes run once per session and are cached by callers (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream tests live in TPCUtils.spec and CodecSelection.spec per-feature branches. No dedicated unit test for this file. Fixture: none required; the version table above is the content.

## Open questions

1. `supportsInsertableStreams` probes by posting a ReadableStream through `window.postMessage`; whether React Native's polyfill passes it (lib-jitsi-meet:modules/browser/BrowserCapabilities.ts:364-381). Resolve with the e2ee Context record and an RN device probe. blocked: runtime check of the RN ReadableStream polyfill
