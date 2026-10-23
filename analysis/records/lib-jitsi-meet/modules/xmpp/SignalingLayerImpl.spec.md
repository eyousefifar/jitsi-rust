---
id: lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/SignalingLayerImpl.spec.ts
lang: ts
loc: 369
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/SignalingLayerImpl.spec.ts"]
fixtures_needed: ["muc/presence/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:service/RTC/SignalingLayer.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

Tests `SignalingLayerImpl`: mute-status and video-type advertisement in presence, and the SourceInfo-driven mute/video-type event derivation from peer presence.

## In the system

Karma unit test over a real `SignalingLayerImpl` with mock chat rooms producing presence payloads (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts:66-369).

## Behavior notes

1. `setTrackMuteStatus` advertises the muted flag in the local presence, per media type, under source-name signaling (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts:67-120).
2. `setTrackVideoType` advertises the video type in presence (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts:121-158).
3. Incoming presence with SourceInfo emits PEER_MUTED_CHANGED/SOURCE_MUTED_CHANGED for legacy users (no SourceInfo), SourceInfo users with ssrc-rewriting off, and SourceInfo with rewriting on (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts:159-274).
4. Ownership validation: SourceInfo for a source owned by another endpoint, or whose negotiated SSRC owner differs, is ignored; an invalid source name does not block the valid entries in the same presence (lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.spec.ts:238-274).

## Rust design

The SourceInfo presence schema (`<SourceInfo>` under jitsi meet muc presence namespace, per-source mute/videoType) is wire truth that the focus also reads. Port the SourceInfo parsing and ownership rules into `crates/protocol`; the presence fixtures are shared with ChatRoom.spec.

## Performance opportunities

None applies. Per presence stanza (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the four presence-derived cases into `crates/protocol` presence tests. Fixtures under `analysis/fixtures/muc/presence/`.

## Open questions

none.
