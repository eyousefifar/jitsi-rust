---
id: lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts
repo: lib-jitsi-meet
path: modules/xmpp/JingleSessionPC.spec.ts
lang: ts
loc: 937
kind: test
priority: 2
target: client
subsystem: client.xmpp
status: done
decision: port
risk: low
requirements: [R-cl-003]
touchpoints: [Jingle, source-add, source-remove]
rust_crates: []
perf_items: 0
tests_to_port: ["modules/xmpp/JingleSessionPC.spec.ts"]
fixtures_needed: ["jingle/content-modify/"]
links:
  - "[[lib-jitsi-meet:modules/xmpp/JingleSessionPC.ts]]"
  - "[[lib-jitsi-meet:modules/xmpp/JingleSession.ts]]"
  - "[[lib-jitsi-meet:modules/sdp/SDP.ts]]"
---
## Purpose

Tests the Jingle session implementation: content-modify with per-source frame heights, source-add/source-remove processing, wedged-audio recovery, and media transfer active switching.

## In the system

Karma unit test over a real `JingleSessionPC` wired to mock connection and chat room objects (lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts:27-937).

## Behavior notes

1. `setReceiverVideoConstraint` over a source map sends a `content-modify` IQ whose XML is pinned exactly: `<jingle action="content-modify"><content name="video" senders="both"><source-frame-height maxHeight="180" sourceName="8d519815-v0" xmlns="http://jitsi.org/jitmeet/video"/>...</content></jingle>`, sent before session-accept (lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts:66-101).
2. A remote content-modify fires the corresponding event on the session emitter (lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts:102-131).
3. `_processSourceAddOrRemove` maps jingle `<source>`/`<ssrc-group>` elements to source entries, handles multiple ssrcs per source and multiple sources, parses the `mid` parameter, rejects non-32-bit ssrcs and unknown ssrc-group semantics (lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts:132-423).
4. `_recoverWedgedAudioSource` recycles the source via source-remove plus source-add only when the slot is unchanged; remapped or removed slots skip recovery (lib-jitsi-meet:modules/xmpp/JingleSessionPC.spec.ts:424-496).

## Rust design

The source-frame-height content-modify and the source add/remove processing are the client half of the bridge-channel/source signaling contract (docs/04 sections 4-5). Port the exact IQ and the ssrc-group parsing rules into `crates/protocol`; the bridge consumes the same shapes.

## Performance opportunities

None applies. Per renegotiation and per constraint change (docs/10-performance-playbook.md#5).

## Tests and fixtures

Port the content-modify IQ equality, the ssrc parsing table, and the recovery cases into `crates/protocol`. Fixture `analysis/fixtures/jingle/content-modify/`.

## Open questions

none.
