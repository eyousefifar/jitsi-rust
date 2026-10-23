---
id: lib-jitsi-meet:modules/xmpp/MediaSessionEvents.ts
repo: lib-jitsi-meet
path: modules/xmpp/MediaSessionEvents.ts
lang: ts
loc: 12
kind: source
priority: 0
target: client
subsystem: client.jingle
status: done
decision: adapt
risk: low
requirements: [R-cl-003]
touchpoints: ["jingle content-modify", "video codec selection"]
rust_crates: []
perf_items: 0
tests_to_port: []
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:JitsiConference.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/MediaSessionEvents.spec.ts]]"
---
## Purpose

Two-value event enum emitted by a media session: `REMOTE_SOURCE_CONSTRAINTS_CHANGED` and `VIDEO_CODEC_CHANGED` (lib-jitsi-meet:modules/xmpp/MediaSessionEvents.ts:1-12).

## In the system

`JingleSessionPC` (a `Listenable` through its base) emits both: constraints on receiving per-source `source-frame-height` in `content-modify` (JingleSessionPC.ts:2584), codec change from `setVideoCodecs` (JingleSessionPC.ts:3042, 3059). `JitsiConference` subscribes to `VIDEO_CODEC_CHANGED` on all three session creations and re-emits it as a conference event (lib-jitsi-meet:JitsiConference.ts:1339-1340, 1702-1703, 2104-2105); `ConnectionQuality` then resets its unmute timer (lib-jitsi-meet:modules/connectivity/ConnectionQuality.ts:249).

## Behavior notes

1. Event names are namespaced strings: `media_session.REMOTE_SOURCE_CONSTRAINTS_CHANGED` and `media_session.VIDEO_CODEC_CHANGED` (MediaSessionEvents.ts:6, 11).
2. `REMOTE_SOURCE_CONSTRAINTS_CHANGED` carries `(session, sourceMaxFrameHeights[])` and fires only when the remote peer sent `source-frame-height` elements (JingleSessionPC.ts:2580-2585). The in-repo consumer is `modules/qualitycontrol/SendVideoController.ts:171`; the outer jitsi-meet app consumes it too (unverified).
3. `VIDEO_CODEC_CHANGED` carries no payload and can fire twice from `setVideoCodecs`: once when the codec list was updated on the peerconnection and once when a renegotiation becomes necessary (JingleSessionPC.ts:3041-3059).

## Rust design

One two-variant enum on the session event bus in a Rust headless client. No crate needed.

## Performance opportunities

None applies: pure event-name constants with no data path (docs/10-performance-playbook.md#5).

## Tests and fixtures

`MediaSessionEvents.spec.ts` exists upstream and asserts the string values (lib-jitsi-meet:modules/xmpp/MediaSessionEvents.spec.ts). Behavior of the emissions is covered by the `jingle/` fixtures of the JingleSessionPC record.

## Open questions

none.
