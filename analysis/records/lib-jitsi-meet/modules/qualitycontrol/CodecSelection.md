---
id: lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts
repo: lib-jitsi-meet
path: modules/qualitycontrol/CodecSelection.ts
lang: ts
loc: 304
kind: source
priority: 2
target: client
subsystem: client.quality
status: done
decision: adapt
risk: high
requirements: [R-cl-003]
touchpoints: ["codec-list", "SourceInfo presence"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: ["jingle/codec-presence"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/browser/BrowserCapabilities.ts]]"
  - "[[lib-jitsi-meet:service/RTC/CodecMimeType.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
---
## Purpose

`CodecSelection` computes, per connection type (jvb versus p2p), the ordered codec preference list the client signals and the per-source screenshare codec, then applies the intersection with remote participants' advertised codecs (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts:33-39, 192-270).

## In the system

Created by `JitsiConference` from `config.videoQuality`. Applies preferences through `session.setVideoCodecs(order, screenshareCodec)` on the active `JingleSessionPC`.

## Behavior notes

1. Base orders: desktop `[AV1, VP9, VP8, H264]`; mobile `[VP8, VP9, H264, AV1]`; mobile P2P `[H264, VP8, VP9, AV1]`, filtered by `RTCRtpReceiver.getCapabilities`, falling back to VP8 when the API is missing or empty (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts:15-17, 150-163).
2. Browser-bug demotions: AV1 is removed entirely on Firefox 156 on the JVB leg (frames assemble but never leave the jitter buffer), on any Firefox when `enableAV1ForFF` is unset, and on WebKit; VP9 is pushed to the end where encode is unsupported (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts:65-132).
3. E2EE forces VP8 only (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts:202-205).
4. The selected order is the local order filtered to codecs every remote participant advertises via presence `codecList` (new model) or `codecType` (legacy); participants without codec presence (the transcriber) are ignored, and visitors' codecs participate (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts:207-260).
5. An empty intersection logs a warning and skips the change, avoiding a codec wipe during joins or leaves (lib-jitsi-meet:modules/qualitycontrol/CodecSelection.ts:252-258).

## Rust design

No port. Behavior reference for the `focus` and `bridge` crates: presence `codec-list` is a client capability the focus must parse and relay, and the bridge must keep per-endpoint codec selection consistent with asymmetric preferences (a client can encode VP8 while decoding AV1). Risk high: codec presence mismatches break media for stock clients, so a fixture is required.

## Performance opportunities

None applies. Runs on join, leave, and explicit codec-change events (docs/10-performance-playbook.md#5).

## Tests and fixtures

Upstream reference test: `CodecSelection.spec.ts` (other agent's batch). Fixture required by this record: one presence snapshot carrying `codecList` plus one carrying legacy `codecType`, used by bridge/focus conformance tests.

## Open questions

1. Whether jicofo honors arbitrary client-sent codec orders or only the first entry. Resolve in the jicofo `CodecSettings` records.
