---
id: lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts
repo: lib-jitsi-meet
path: modules/videosipgw/VideoSIPGW.ts
lang: ts
loc: 154
kind: source
priority: 2
target: client
subsystem: client.videosipgw
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["http://jitsi.org/protocol/jibri"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/videosipgw/JitsiVideoSIPGWSession.ts]]"
  - "[[lib-jitsi-meet:modules/videosipgw/VideoSIPGWConstants.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
---
## Purpose

`VideoSIPGW` is the per-room manager for SIP-gateway (jigasi) sessions: it checks availability, creates sessions, and folds room presence into their state machines (lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts:28-40).

## In the system

Created by `JitsiConference` with the room's `ChatRoom`; state changes emit `XMPPEvents.VIDEO_SIP_GW_SESSION_STATE_CHANGED` (lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts:150-152).

## Behavior notes

1. `createVideoSIPGWSession` refuses when the component is not `available`, returning an `Error` instead of a session (lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts:108-120).
2. Presence from the SIP gateway (jibri-namespaced updates from jigasi) updates the matching session's state; state changes are emitted on the room's event emitter (lib-jitsi-meet:modules/videosipgw/VideoSIPGW.ts:122-152).

## Rust design

No port. Behavior reference for the `sip` crate: jigasi's presence updates must match the parse shape this manager reads, and the availability status must be advertised for clients to offer the feature.

## Performance opportunities

None applies. Presence-event-rate management (docs/10-performance-playbook.md#5).

## Tests and fixtures

No dedicated upstream test. No new fixtures required.

## Open questions

none
