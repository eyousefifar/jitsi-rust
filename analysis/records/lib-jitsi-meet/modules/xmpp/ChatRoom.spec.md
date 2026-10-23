---
id: lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/ChatRoom.spec.ts
lang: ts
loc: 1472
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: [MUC]
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/ChatRoom.spec.ts"]
fixtures_needed: ["muc/presence/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/ChatRoom.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/SignalingLayerImpl.ts]]"
  - "[[lib-jitsi-meet:service/xmpp/XMPPEvents.ts]]"
---
## Purpose

Tests MUC presence handling and message serialization in `ChatRoom`: packet2JSON, participant property dispatch, status/muc-user/identity parsing, bot detection, and sendMessage.

## In the system

Karma unit test. It feeds strophe presence trees into `packet2JSON` and `onPresence` over a `ChatRoom` prototype instance (lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts:33-1472).

## Behavior notes

1. `packet2JSON` maps element attributes to an attributes object, element text to value, and children to a children array (lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts:41-154).
2. Presence status parses into the participant property listener path without throwing when no listener is set (lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts:176-226).
3. MUC user items parse into role/affiliation/jid and the replace-user case reassigns the identity (lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts:227-296).
4. Identity parsing covers all user fields, custom fields, `hidden-from-recorder` and `video-hidden-from-recorder` gated behind feature flags, and bot identity (lib-jitsi-meet:modules/xmpp/ChatRoom.spec.ts:297-582).

## Rust design

The presence-derived participant model is what the focus and MUC server also produce, so these vectors are cross-side truth. Port the presence fixtures into `crates/xmpp` MUC tests and `crates/focus` participant parsing; the client-side translation itself stays TS (R-cl-003).

## Performance opportunities

None applies to the test. In production packet2JSON runs per stanza; a Nitro native parser must produce the same shape without per-attribute allocations (docs/05, C1; docs/10-performance-playbook.md#5).

## Tests and fixtures

Extract the presence XML fixtures to `analysis/fixtures/muc/presence/`; port the parsing assertions to `crates/xmpp`/`crates/focus` conformance tests.

## Open questions

none.
