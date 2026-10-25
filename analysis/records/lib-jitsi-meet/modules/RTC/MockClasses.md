---
id: lib-jitsi-meet:modules/RTC/MockClasses.ts
repo: lib-jitsi-meet
path: modules/RTC/MockClasses.ts
lang: ts
loc: 468
kind: source
priority: 0
target: client
subsystem: client.testing
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["SDP offer/answer"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["sdp/"]
links:
  - "[[lib-jitsi-meet:modules/RTC/TraceablePeerConnection.ts]]"
  - "[[lib-jitsi-meet:modules/RTC/RTC.js]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
---
## Purpose

`MockClasses.ts` holds the shared test doubles for the RTC layer: `MockRTCPeerConnection` with a hardcoded two-m-line SDP, `MockPeerConnection` standing in for `TraceablePeerConnection`, `MockRTC` standing in for the `RTC` service, `MockSignalingLayerImpl`, `MockTrack`, and `MockJitsiLocalTrack` (lib-jitsi-meet:modules/RTC/MockClasses.ts:14, 123, 308, 336, 380, 413).

## In the system

Test files import these classes; the comment on `MockPeerConnection` says "add things as needed, but only things useful for all tests" (lib-jitsi-meet:modules/RTC/MockClasses.ts:121-122, 306). Nothing in the production path imports this file (grep for `MockClasses` outside specs shows none; unverified).

## Behavior notes

1. The embedded SDP (lib-jitsi-meet:modules/RTC/MockClasses.ts:34-116) is a compact reference offer and worth keeping as a fixture: BUNDLE of m-lines 0 and 1, `a=extmap-allow-mixed`, opus 111 with telephone-event 126, VP9 profile-id 2 (100) and profile-id 0 (98), VP8 96, AV1 45, full RTCP feedback sets (goog-remb, transport-cc, ccm fir, nack, nack pli), the standard header extension list (toffset, abs-send-time, video-orientation, transport-wide-cc, playout-delay, video-content-type, video-timing, color-space, mid, rid, rrid), `setup:actpass` on video, one ICE ufrag and pwd pair shared by both m-lines, and `a=ssrc-group:FID 4004 4005` for RTX with source names `a8f7g30-a0` and `a8f7g30-v0` in `a=ssrc name`.
2. The source-name attribute is `a=ssrc:<ssrc> name:<sourceName>` (lib-jitsi-meet:modules/RTC/MockClasses.ts:58, 112-113). This is how the client reads source names from SDP before source signaling arrives.
3. `MockPeerConnection.getConfiguredVideoCodecs` parses the SDP with `sdp-transform` and lowercases the video m-line codecs (lib-jitsi-meet:modules/RTC/MockClasses.ts:202-213).
4. `MockSignalingLayerImpl.setPeerMediaInfo` models the join default: muted true, videoType camera, plus the codec list and legacy codec from presence (lib-jitsi-meet:modules/RTC/MockClasses.ts:362-373).
5. The mocks return inert values for everything else: empty descriptions, `sendrecv` desired direction, no true simulcast, resolved promises for SDP setters (lib-jitsi-meet:modules/RTC/MockClasses.ts:155-301).

## Rust design

No port. The file is a fixture in disguise. Action for the corpus:

1. Split the embedded SDP of fact 1 into `analysis/fixtures/sdp/mock-local-offer.sdp` and use it for `crates/bridge` and `crates/focus` SDP parsing tests. It exercises the exact codec and extension surface a wire-compatible bridge must negotiate.
2. Model the join-default media info of fact 4 in the focus tests: a newly seen endpoint is muted with camera video type until presence says otherwise.
3. A Rust test suite mirrors these mocks with trait-based doubles (`trait PeerConnectionLike`), not classes.

## Performance opportunities

None applies. Test-only code with no runtime presence (docs/10-performance-playbook.md#5: no data path).

## Tests and fixtures

This file is the upstream test infrastructure itself. The fixture to extract is the SDP of fact 1 (new fixture set `sdp/`). No tests to port; the consuming specs (`JitsiConference.spec.ts` and others) define behavior indirectly.

## Open questions

1. Which spec files import `MockClasses.ts`. Resolve with a repo-wide grep in a second pass; the list identifies which behaviors these doubles actually cover. resolved: importers: LocalSdpMunger.spec.ts, QualityController.spec.ts, CodecSelection.spec.ts, TPCUtils.spec.ts (grep)
