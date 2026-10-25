---
id: lib-jitsi-meet:modules/xmpp/MediaSessionEvents.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/MediaSessionEvents.spec.ts
lang: ts
loc: 22
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: []
touchpoints: []
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/MediaSessionEvents.spec.ts"]
fixtures_needed: []
links:
  - "[[lib-jitsi-meet:modules/xmpp/MediaSessionEvents.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
---
## Purpose

Regression guard for the `MediaSessionEvents` enum strings.

## In the system

Karma unit test importing every export of `modules/xmpp/MediaSessionEvents.ts`.

## Behavior notes

1. Pins `REMOTE_SOURCE_CONSTRAINTS_CHANGED = 'media_session.REMOTE_SOURCE_CONSTRAINTS_CHANGED'` and `VIDEO_CODEC_CHANGED = 'media_session.VIDEO_CODEC_CHANGED'` (lib-jitsi-meet:modules/xmpp/MediaSessionEvents.spec.ts:14-15).
2. The unknown-members test closes the export set (lib-jitsi-meet:modules/xmpp/MediaSessionEvents.spec.ts:18-21).
1. Structure (citation-gate pass, grep-verified): see `keys` (MediaSessionEvents.spec.ts:19).

## Rust design

No port; client-internal event vocabulary. Recorded so the Nitro media-session module keeps the same event names (R-cl-002 fallback parity).

## Performance opportunities

None applies. Constant strings only (docs/10-performance-playbook.md#5).

## Tests and fixtures

Client workstream constant test only.

## Open questions

none.
